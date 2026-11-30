//! The game connection through the relay (`docs/relay.md`, "The connections"; inferred, `main:docs/client-game.md`,
//! "The game connection", 3.7.12.12 and 3.7.13.17). The client speaks first, a frame holding its ticket; the relay
//! finds where that ticket's game goes, connects there, relays the frame first, then every byte both ways untouched,
//! splitting each way into frames for the protocol as it copies (`docs/protocol.md`, "The tap"). The bot's frames go
//! to the game server between the client's (`docs/relay.md`, "The bot's frames", ADR 0021).

use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use tokio::time::Instant;

use super::capture::{Recorder, Recording};
use super::connection_phase::connect;
use super::frame::{self, Ends, Frames};
use super::handover::{GameServer, Handover, Waiting};
use crate::protocol::{self, Session};

/// How long the client's first frame may take to come whole; it speaks first, at once (inferred, 3.7.12.12).
const FIRST_FRAME: Duration = Duration::from_secs(5);
/// The most the first frame may hold; it is 76 bytes (inferred, 3.7.12.12).
const FIRST_FRAME_LIMIT: usize = 64 * 1024;

/// How much one read may take: a game server's frames are up to 88,581 bytes (verified, 3.7.13.17), most far smaller.
const READ: usize = 64 * 1024;

/// How many of the bot's frames may wait for the client's frame in progress to end, or for the copy to take them: the
/// bot sends one request at a time, each an act waiting for its answer (ADR 0021), so more waiting is a bug.
const BOT_WAITING: usize = 16;

/// Writes the bot's frames to one game connection's server, each whole between two of the client's: the relay holds
/// the client's bytes only until its frame in progress ends (inferred, `main:docs/client-game.md`, D61, 3.7.12.12).
/// Its frames are recorded in the connection's capture, as format 2's own records; the protocol is not given them,
/// so that it reads the client's requests alone.
#[derive(Debug, Clone)]
pub(crate) struct BotFrames {
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the bot's acts send through it from step 4's F3 and R1")
    )]
    frames: mpsc::Sender<Vec<u8>>,
}

/// A frame of the bot's the relay will not write.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the bot's acts send through it from step 4's F3 and R1")
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum BotFrameRefused {
    #[error("the bot's frame is not one whole frame")]
    NotAFrame,
    #[error("too many of the bot's frames already wait to be written")]
    Full,
    #[error("the game connection closed, or its client's bytes are no longer in frames")]
    Closed,
}

impl BotFrames {
    /// Gives the relay `frame`, a whole frame, header included, to write to the game server between the client's
    /// frames, as soon as the client's frame in progress, if any, ends; never waits.
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the bot's acts send through it from step 4's F3 and R1")
    )]
    pub(crate) fn send(&self, frame: Vec<u8>) -> Result<(), BotFrameRefused> {
        if !matches!(frame::whole(&frame), Ok(Some(length)) if length == frame.len()) {
            return Err(BotFrameRefused::NotAFrame);
        }
        self.frames.try_send(frame).map_err(|error| match error {
            mpsc::error::TrySendError::Full(_) => BotFrameRefused::Full,
            mpsc::error::TrySendError::Closed(_) => BotFrameRefused::Closed,
        })
    }
}

/// Which side sent a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Client,
    Server,
}

/// What happened to a game connection, for the relay's status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Game {
    /// Relayed to its game server: one more game connection.
    Opened,
    /// What the protocol read of the `number`th game connection, at most once a second; `None` once it ended.
    Protocol(u64, Option<Session>),
    /// A relayed game connection ended.
    Closed,
    /// Closed before reaching a game server: no whole first frame in time, no waiting ticket in it, or the game
    /// server could not be reached.
    Refused,
}

/// Accepts game connections on `listener` until the task is aborted; its connections end with it.
/// With `recording`, each game connection is also recorded there (`D3B_RECORD`, `docs/protocol.md`).
pub(crate) async fn serve(
    listener: TcpListener,
    handover: Arc<Mutex<Handover>>,
    recording: Option<Recording>,
    report: impl Fn(Game) + Clone + Send + Sync + 'static,
    observe: super::Observe,
) {
    let recording = recording.map(Arc::new);
    let mut connections = JoinSet::new();
    let mut accepted: u64 = 0;
    loop {
        let Ok((client, _)) = listener.accept().await else {
            // Out of sockets, say: wait rather than spin.
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        };
        let _ = client.set_nodelay(true);
        let handover = Arc::clone(&handover);
        let report = report.clone();
        accepted += 1;
        let number = accepted;
        let recording = recording.clone();
        let observe = Arc::clone(&observe);
        connections.spawn(async move {
            let opened = {
                let report = report.clone();
                move |waiting: &Waiting, bot: BotFrames| {
                    report(Game::Opened);
                    let report = move |session| report(Game::Protocol(number, session));
                    let observer = observe(number, waiting.build.as_deref(), bot);
                    let protocol = protocol::open(waiting.build.clone(), report, observer);
                    move |side, body: Option<&[u8]>| protocol.give(side, body)
                }
            };
            let connect = |server: GameServer| async move { connect(&server.host, server.port).await.ok() };
            let record = |waiting: &Waiting| {
                let build = waiting.build.as_deref();
                recording
                    .as_deref()
                    .map(|recording| recording.start(&waiting.server, build, std::time::SystemTime::now(), number))
            };
            let relayed = relay(client, &handover, connect, opened, record).await;
            report(if relayed { Game::Closed } else { Game::Refused });
        });
        while connections.try_join_next().is_some() {}
    }
}

/// Relays one game connection: reads the client's first frame, takes what waits for its ticket from `handover`,
/// reaches its game server through `connect`, says so through `opened` with the connection's [`BotFrames`], which
/// gives the tap, relays the bytes read so far, then both ways until both sides are done, writing the bot's frames
/// between the client's, giving the tap the body of every frame each side sent, the first one included, or `None` once
/// a side is no longer in frames, and the recorder `record` makes for what waited for the ticket, if any, every read
/// and every frame of the bot's. `false` when it closed before reaching a game server.
pub(crate) async fn relay<C, S, F, T>(
    mut client: C,
    handover: &Mutex<Handover>,
    connect: impl FnOnce(GameServer) -> F,
    opened: impl FnOnce(&Waiting, BotFrames) -> T,
    record: impl FnOnce(&Waiting) -> Option<Recorder>,
) -> bool
where
    C: AsyncRead + AsyncWrite + Unpin,
    S: AsyncRead + AsyncWrite + Unpin,
    F: Future<Output = Option<S>>,
    T: Fn(Side, Option<&[u8]>) + Sync,
{
    let Some(read) = first_frame(&mut client).await else {
        return false;
    };
    let Some((header, body)) = frame::header(&read).ok().flatten() else {
        return false;
    };
    let waiting = handover
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take_from(&read[header..header + body], Instant::now().into_std());
    let Some(waiting) = waiting else {
        return false;
    };
    let Some(mut server) = connect(waiting.server.clone()).await else {
        return false;
    };
    let (frames, bot) = mpsc::channel(BOT_WAITING);
    let tap = opened(&waiting, BotFrames { frames });
    let recorder = record(&waiting);
    let note = |side, bytes: &[u8]| {
        if let Some(recorder) = &recorder {
            recorder.record(side, bytes);
        }
    };
    let note_bot = |frame: &[u8]| {
        if let Some(recorder) = &recorder {
            recorder.record_bot(frame);
        }
    };
    note(Side::Client, &read);
    if server.write_all(&read).await.is_ok() {
        let mut from_client = Some(Frames::default());
        tapped(&mut from_client, &read, &|body| tap(Side::Client, body));
        // A client whose first read is not frames can take none of the bot's: its way closes at once.
        let mut ends = Ends::default();
        let bot = ends.push(&read).is_ok().then(|| Bot {
            frames: Some(bot),
            ends,
            record: note_bot,
        });
        let (client_read, client_write) = tokio::io::split(client);
        let (server_read, server_write) = tokio::io::split(server);
        // Both ways at once, the first error ending both, as `copy_bidirectional` did.
        let _ = tokio::try_join!(
            pump(
                client_read,
                server_write,
                from_client,
                bot,
                |bytes| note(Side::Client, bytes),
                |body| tap(Side::Client, body)
            ),
            pump(
                server_read,
                client_write,
                Some(Frames::default()),
                None::<Bot<fn(&[u8])>>,
                |bytes| note(Side::Server, bytes),
                |body| tap(Side::Server, body)
            ),
        );
    }
    if let Some(recorder) = recorder {
        recorder.finish().await;
    }
    true
}

/// Copies `from` to `to` read by read, each read written before anything else, then given to `record` and split into
/// frames for `tap`; once `from` ends, shuts `to` down and returns, the other way going on. A stream that is no longer
/// in frames stops the frames, never the copy, and `tap` hears `None` once. With `bot`, each of the bot's frames is
/// written whole between two of `from`'s frames: at once between frames, else once the frame in progress ends, the
/// rest of that read after it; a stream no longer in frames drops the bot's frames waiting and refuses the next.
async fn pump<R: Fn(&[u8])>(
    mut from: impl AsyncRead + Unpin,
    mut to: impl AsyncWrite + Unpin,
    mut frames: Option<Frames>,
    mut bot: Option<Bot<R>>,
    record: impl Fn(&[u8]),
    tap: impl Fn(Option<&[u8]>),
) -> std::io::Result<()> {
    let mut buffer = vec![0; READ];
    let mut held: Vec<Vec<u8>> = Vec::new();
    loop {
        tokio::select! {
            // The client's bytes first: a frame of the bot's never waits on them longer than their frame in progress.
            biased;
            count = from.read(&mut buffer) => {
                let count = count?;
                if count == 0 {
                    return to.shutdown().await;
                }
                let bytes = &buffer[..count];
                let end = match bot.as_mut().map(|bot| bot.ends.push(bytes)) {
                    Some(Ok(end)) => end.filter(|_| !held.is_empty()),
                    Some(Err(_)) => {
                        // Its frames' ends are lost: nothing of the bot's is written any more.
                        bot = None;
                        held.clear();
                        None
                    }
                    None => None,
                };
                if let (Some(end), Some(bot)) = (end, &bot) {
                    to.write_all(&bytes[..end]).await?;
                    record(&bytes[..end]);
                    for frame in held.drain(..) {
                        to.write_all(&frame).await?;
                        (bot.record)(&frame);
                    }
                    to.write_all(&bytes[end..]).await?;
                    if end < count {
                        record(&bytes[end..]);
                    }
                } else {
                    to.write_all(bytes).await?;
                    record(bytes);
                }
                to.flush().await?;
                tapped(&mut frames, bytes, &tap);
            }
            frame = next(&mut bot), if held.len() < BOT_WAITING => match (frame, &bot) {
                (Some(frame), Some(Bot { ends, record, .. })) if held.is_empty() && ends.between() => {
                    to.write_all(&frame).await?;
                    to.flush().await?;
                    record(&frame);
                }
                (Some(frame), _) => held.push(frame),
                // No one can send more; those held still go where they belong.
                (None, _) => {
                    if let Some(bot) = &mut bot {
                        bot.frames = None;
                    }
                }
            },
        }
    }
}

/// The bot's frames a pump writes between its stream's frames, while that stream is in frames: those it receives
/// (`None` once no one can send one), where that stream's frames end, and where each frame written is recorded.
struct Bot<R> {
    frames: Option<mpsc::Receiver<Vec<u8>>>,
    ends: Ends,
    record: R,
}

/// The next frame of the bot's; `None` once no one can send one, and never while nothing can come.
async fn next<R>(bot: &mut Option<Bot<R>>) -> Option<Vec<u8>> {
    match bot {
        Some(Bot {
            frames: Some(frames), ..
        }) => frames.recv().await,
        _ => std::future::pending().await,
    }
}

/// Gives `tap` the frames `bytes` completes; at the reader's first error, `None`, and drops the reader, so that it gives
/// nothing more.
fn tapped(frames: &mut Option<Frames>, bytes: &[u8], tap: &impl Fn(Option<&[u8]>)) {
    if let Some(reader) = frames
        && reader.push(bytes, |body| tap(Some(body))).is_err()
    {
        *frames = None;
        tap(None);
    }
}

/// The bytes the client sent until its first frame is whole, within [`FIRST_FRAME`]; `None` when it is not, or is
/// not a frame, or is larger than [`FIRST_FRAME_LIMIT`].
async fn first_frame(client: &mut (impl AsyncRead + Unpin)) -> Option<Vec<u8>> {
    let mut read = Vec::new();
    let mut chunk = vec![0; 8192];
    let deadline = Instant::now() + FIRST_FRAME;
    loop {
        match frame::header(&read) {
            Ok(Some((header, body))) if body <= FIRST_FRAME_LIMIT => {
                if read.len() >= header + body {
                    return Some(read);
                }
            }
            Ok(None) => {}
            Ok(Some(_)) | Err(_) => return None,
        }
        let count = tokio::time::timeout_at(deadline, client.read(&mut chunk))
            .await
            .ok()?
            .ok()?;
        if count == 0 {
            return None;
        }
        read.extend_from_slice(&chunk[..count]);
    }
}

#[cfg(test)]
mod tests;
