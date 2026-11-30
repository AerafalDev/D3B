//! The connection phase through the relay (`docs/relay.md`, "The connections"; inferred, `main:docs/client.md`, "The
//! connection phase on the wire", 3.7.12.12 and 3.7.13.17): the client's identification and server selection, and
//! their answers. Every byte passes untouched but the server-selection answer, whose game host and ports become the
//! relay's, so that the game connection comes through it too.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio::time::Instant;

use super::handover::{GameServer, Handover, Ticket, Waiting};
use super::redirect::ankama_config::is_host_name;
use super::wire::{self, Field, Value};
use super::{ADDRESS, GAME_PORT, frame};

/// How long a server frame may take to come whole once begun: the selection's answer came 29 ms after the request
/// (inferred, 3.7.12.12).
const HOLD: Duration = Duration::from_secs(5);
/// The most of one server frame that is held; the answers are 455 and 83 bytes (inferred, 3.7.12.12).
const HOLD_LIMIT: usize = 64 * 1024;

/// The longest build read from an identification; the client's is 9 bytes (verified, 3.7.13.17).
const BUILD_LIMIT: usize = 32;

/// What a connection phase did, for the relay's status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Handed {
    /// The selection's answer was rewritten: the game connection comes to the relay.
    Over,
    /// The client asked for a server and the answer was not understood: it passed untouched, so the game connection
    /// goes straight to Ankama.
    NotUnderstood,
    /// The client never chose a server.
    NotAsked,
}

/// Accepts connection phases on `listener`, each relayed to Ankama's connection host `host` (as the last configuration
/// names it) on the port the client chose, until the task is aborted; its connections end with it. `report` hears how
/// each one ended.
pub(crate) async fn serve(
    listener: TcpListener,
    host: Arc<Mutex<String>>,
    handover: Arc<Mutex<Handover>>,
    report: impl Fn(Handed) + Clone + Send + 'static,
) {
    let port = listener.local_addr().map_or(0, |address| address.port());
    let mut connections = JoinSet::new();
    loop {
        let Ok((client, _)) = listener.accept().await else {
            // Out of sockets, say: wait rather than spin.
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        let host = host.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
        let handover = Arc::clone(&handover);
        let report = report.clone();
        connections.spawn(async move {
            let Ok(server) = connect(&host, port).await else {
                return;
            };
            let _ = client.set_nodelay(true);
            let handed = relay(client, server, &handover).await;
            report(handed);
        });
        while connections.try_join_next().is_some() {}
    }
}

/// Connects to `host` on `port`, trying each of its addresses: Ankama's hosts are load balancers of three addresses,
/// resolved at each connection (inferred, `main:docs/client.md`, "Configuration"). A loopback address is skipped, so
/// the relay never connects to itself.
pub(crate) async fn connect(host: &str, port: u16) -> std::io::Result<TcpStream> {
    /// How long a connection to one of Ankama's addresses may take.
    const CONNECT: Duration = Duration::from_secs(10);

    let mut last = std::io::Error::new(std::io::ErrorKind::NotFound, "the host has no address");
    let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host, port)).await?.collect();
    for address in addresses.into_iter().filter(|address| !is_loopback(address)) {
        match tokio::time::timeout(CONNECT, TcpStream::connect(address)).await {
            Ok(Ok(stream)) => {
                let _ = stream.set_nodelay(true);
                return Ok(stream);
            }
            Ok(Err(error)) => last = error,
            Err(_) => last = std::io::Error::from(std::io::ErrorKind::TimedOut),
        }
    }
    Err(last)
}

/// Whether `address` reaches this machine, an IPv4 address written as IPv6 included.
fn is_loopback(address: &SocketAddr) -> bool {
    address.ip().to_canonical().is_loopback()
}

/// Relays one connection phase both ways until both sides are done, or a length that is not a frame's closes it. The
/// build the client's identification names goes to the handover with the ticket.
pub(crate) async fn relay<C, S>(client: C, server: S, handover: &Mutex<Handover>) -> Handed
where
    C: AsyncRead + AsyncWrite + Unpin,
    S: AsyncRead + AsyncWrite + Unpin,
{
    let (mut client_read, mut client_write) = tokio::io::split(client);
    let (mut server_read, mut server_write) = tokio::io::split(server);
    let asked = AtomicBool::new(false);
    let build = OnceLock::new();
    let upstream = async {
        let closing = watch_requests(&mut client_read, &mut server_write, &asked, &build).await;
        let _ = server_write.shutdown().await;
        closing
    };
    let downstream = async {
        let ended = pass_answers(&mut server_read, &mut client_write, &asked, &build, handover).await;
        let _ = client_write.shutdown().await;
        ended
    };
    tokio::pin!(upstream, downstream);
    // Both directions run in this one task, so the client's request is noted before the server's answer is read. A
    // length that is not a frame's closes both at once (`docs/relay.md`, "The connections").
    let handed = tokio::select! {
        closing = &mut upstream => {
            if closing { Handed::NotAsked } else { (&mut downstream).await.0 }
        }
        (handed, closing) = &mut downstream => {
            if !closing {
                (&mut upstream).await;
            }
            handed
        }
    };
    if handed == Handed::NotAsked && asked.load(Ordering::Relaxed) {
        return Handed::NotUnderstood;
    }
    handed
}

/// Copies the client's bytes to the server as they come, noting the first build an identification names and when a
/// frame asks for a server. Frames are only read, never changed; past one too large to hold, the rest is only copied.
/// `true` when a length is not a frame's, which closes the connection.
async fn watch_requests(
    from: &mut (impl AsyncRead + Unpin),
    to: &mut (impl AsyncWrite + Unpin),
    asked: &AtomicBool,
    build: &OnceLock<String>,
) -> bool {
    let mut buffer = Vec::new();
    let mut framed = true;
    // On the heap, so that each connection's task stays small.
    let mut chunk = vec![0; 8192];
    loop {
        let read = match from.read(&mut chunk).await {
            Ok(0) | Err(_) => return false,
            Ok(read) => read,
        };
        if !framed {
            if to.write_all(&chunk[..read]).await.is_err() {
                return false;
            }
            continue;
        }
        buffer.extend_from_slice(&chunk[..read]);
        loop {
            match frame::header(&buffer) {
                Ok(Some((header, body))) if buffer.len() >= header + body => {
                    let frame = &buffer[header..header + body];
                    if build.get().is_none()
                        && let Some(version) = client_version(frame)
                    {
                        let _ = build.set(version);
                    }
                    if is_selection_request(frame) {
                        asked.store(true, Ordering::Relaxed);
                    }
                    buffer.drain(..header + body);
                }
                Ok(Some((_, body))) if body > HOLD_LIMIT => {
                    framed = false;
                    buffer = Vec::new();
                    break;
                }
                Ok(_) => break,
                Err(_) => return true,
            }
        }
        // Written once read, so that a length that is not a frame's never reaches the server.
        if to.write_all(&chunk[..read]).await.is_err() {
            return false;
        }
    }
}

/// Copies the server's bytes to the client a whole frame at a time, so that the selection's answer, once the client
/// asked for a server, is rewritten when understood, its ticket handed over with the client's `build`. A frame not
/// whole within [`HOLD`] of its first byte, or over [`HOLD_LIMIT`], passes as it came, and the rest is only copied.
/// Also `true` when a length is not a frame's, which closes the connection.
async fn pass_answers(
    from: &mut (impl AsyncRead + Unpin),
    to: &mut (impl AsyncWrite + Unpin),
    asked: &AtomicBool,
    build: &OnceLock<String>,
    handover: &Mutex<Handover>,
) -> (Handed, bool) {
    let mut buffer: Vec<u8> = Vec::new();
    // On the heap, so that each connection's task stays small.
    let mut chunk = vec![0; 8192];
    let mut handed = Handed::NotAsked;
    let mut begun: Option<Instant> = None;
    loop {
        let read = match begun {
            Some(begun) => tokio::time::timeout_at(begun + HOLD, from.read(&mut chunk)).await,
            None => Ok(from.read(&mut chunk).await),
        };
        let read = match read {
            Ok(Ok(0) | Err(_)) => {
                let _ = to.write_all(&buffer).await;
                return (handed, false);
            }
            Ok(Ok(read)) => read,
            Err(_) => return (copy(&buffer, from, to, handed).await, false),
        };
        buffer.extend_from_slice(&chunk[..read]);
        let mut completed = false;
        loop {
            match frame::header(&buffer) {
                Ok(Some((header, body))) if buffer.len() >= header + body => {
                    let total = header + body;
                    let rewritten = (handed == Handed::NotAsked && asked.load(Ordering::Relaxed))
                        .then(|| {
                            let now = Instant::now().into_std();
                            rewrite_selection(&buffer[header..total], handover, build.get().cloned(), now)
                        })
                        .flatten();
                    if rewritten.is_some() {
                        // Handed over even if the client is gone: the ticket waits in the handover.
                        handed = Handed::Over;
                    }
                    let written = to.write_all(rewritten.as_deref().unwrap_or(&buffer[..total])).await;
                    if written.is_err() {
                        return (handed, false);
                    }
                    buffer.drain(..total);
                    completed = true;
                    if rewritten.is_some() {
                        return (copy(&buffer, from, to, handed).await, false);
                    }
                }
                Ok(Some((_, body))) if body > HOLD_LIMIT => return (copy(&buffer, from, to, handed).await, false),
                Ok(_) => break,
                Err(_) => return (handed, true),
            }
        }
        // The hold runs from the first byte of the frame held, never through a silence between frames.
        begun = match (buffer.is_empty(), completed, begun) {
            (true, _, _) => None,
            (false, false, Some(begun)) => Some(begun),
            (false, _, _) => Some(Instant::now()),
        };
    }
}

/// Writes what is held, then copies the rest untouched.
async fn copy(
    held: &[u8],
    from: &mut (impl AsyncRead + Unpin),
    to: &mut (impl AsyncWrite + Unpin),
    handed: Handed,
) -> Handed {
    if to.write_all(held).await.is_ok() {
        let _ = tokio::io::copy(from, to).await;
    }
    handed
}

/// Whether a client frame's body asks for a server: `request = 1 { id = 1, server_selection = 4 }` (path 1.4,
/// `artifacts/studies/relay.md`, addendum).
fn is_selection_request(body: &[u8]) -> bool {
    only(body, 1).is_some_and(|request| {
        wire::fields(request)
            .map_while(Result::ok)
            .any(|field| field.number == 4)
    })
}

/// The client's build its identification names: `request = 1 { identification = 3 { client_version = 5 } }` (path
/// 1.3.5, verified: equal to the build each of the owner's 171 connection phases of 3.7.12.12 and 3.7.13.17 recorded,
/// `artifacts/studies/protocol.md`, section 6). `None` unless read whole and made of digits and dots, at most
/// [`BUILD_LIMIT`] bytes, as the `version` file writes it: it names capture files and picks the protocol's pins.
fn client_version(body: &[u8]) -> Option<String> {
    let request = whole(only(body, 1)?)?;
    let identification = whole(bytes_of(&request, 3)?)?;
    let version = std::str::from_utf8(bytes_of(&identification, 5)?).ok()?;
    let digits = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    (version.len() <= BUILD_LIMIT && version.split('.').all(digits)).then(|| version.to_owned())
}

/// The selection's answer rewritten to send the game connection to the relay, as a whole frame; its ticket and real
/// game server are put in the handover with the client's `build`. `None` when `body` is not that answer, read whole and
/// of the expected shape: `response = 2 { id = 1, server_selection = 4 { success = 1 { ticket = 1, host = 2, ports = 3
/// } } }`, a ticket of 32 letters and digits, a host name, packed ports from 1 to 65535 (path 2.4.1,
/// `artifacts/studies/relay.md`, addendum; the shape checks are the owner's choice for builds not measured,
/// 2026-11-11).
fn rewrite_selection(
    body: &[u8],
    handover: &Mutex<Handover>,
    build: Option<String>,
    now: std::time::Instant,
) -> Option<Vec<u8>> {
    let response = whole(only(body, 2)?)?;
    let selection = bytes_of(&response, 4)?;
    let success = whole(only(selection, 1)?)?;
    let [
        Field {
            number: 1,
            value: Value::Bytes(ticket),
        },
        Field {
            number: 2,
            value: Value::Bytes(host),
        },
        Field {
            number: 3,
            value: Value::Bytes(ports),
        },
    ] = success.as_slice()
    else {
        return None;
    };
    let host = std::str::from_utf8(host).ok().filter(|host| is_host_name(host))?;
    let ticket_waiting = Ticket::new(ticket)?;
    let port = *packed_ports(ports)?.first()?;

    let relay_host = ADDRESS.to_string();
    let mut relay_ports = Vec::new();
    wire::write_varint(u64::from(GAME_PORT), &mut relay_ports);
    let new_success = encoded(&[
        Field {
            number: 1,
            value: Value::Bytes(ticket),
        },
        Field {
            number: 2,
            value: Value::Bytes(relay_host.as_bytes()),
        },
        Field {
            number: 3,
            value: Value::Bytes(&relay_ports),
        },
    ]);
    let new_selection = encoded(&[Field {
        number: 1,
        value: Value::Bytes(&new_success),
    }]);
    let new_response = encoded(&replaced(&response, 4, &new_selection));
    let new_body = encoded(&[Field {
        number: 2,
        value: Value::Bytes(&new_response),
    }]);

    let server = GameServer {
        host: host.to_owned(),
        port,
    };
    handover.lock().unwrap_or_else(std::sync::PoisonError::into_inner).put(
        ticket_waiting,
        Waiting { server, build },
        now,
    );
    let mut frame = Vec::with_capacity(new_body.len() + 2);
    frame::encode(&new_body, &mut frame);
    Some(frame)
}

/// The fields of `message` when it encodes back to its own bytes, so that nothing was missed.
fn whole(message: &[u8]) -> Option<Vec<Field<'_>>> {
    let fields: Vec<Field<'_>> = wire::fields(message).collect::<Result<_, _>>().ok()?;
    (encoded(&fields) == message).then_some(fields)
}

/// The value of `message`'s only field, when it is the length-delimited field `number` and the message is whole.
fn only(message: &[u8], number: u32) -> Option<&[u8]> {
    match whole(message)?.as_slice() {
        [
            Field {
                number: found,
                value: Value::Bytes(bytes),
            },
        ] if *found == number => Some(bytes),
        _ => None,
    }
}

/// The value of the one length-delimited field `number` among `fields`.
fn bytes_of<'a>(fields: &[Field<'a>], number: u32) -> Option<&'a [u8]> {
    let mut found = fields.iter().filter(|field| field.number == number);
    match (found.next(), found.next()) {
        (
            Some(Field {
                value: Value::Bytes(bytes),
                ..
            }),
            None,
        ) => Some(bytes),
        _ => None,
    }
}

fn replaced<'a>(fields: &[Field<'a>], number: u32, bytes: &'a [u8]) -> Vec<Field<'a>> {
    fields
        .iter()
        .map(|field| {
            if field.number == number {
                Field {
                    number,
                    value: Value::Bytes(bytes),
                }
            } else {
                *field
            }
        })
        .collect()
}

fn encoded(fields: &[Field<'_>]) -> Vec<u8> {
    let mut out = Vec::new();
    wire::encode(fields, &mut out);
    out
}

/// Packed varints as ports, each from 1 to 65535, at least one.
fn packed_ports(mut bytes: &[u8]) -> Option<Vec<u16>> {
    let mut ports = Vec::new();
    while !bytes.is_empty() {
        let (value, used) = wire::read_varint(bytes)?;
        ports.push(u16::try_from(value).ok().filter(|&port| port != 0)?);
        bytes = &bytes[used..];
    }
    (!ports.is_empty()).then_some(ports)
}

#[cfg(test)]
mod tests;
