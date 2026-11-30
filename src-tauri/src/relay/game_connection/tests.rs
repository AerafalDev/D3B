use tokio::io::DuplexStream;

use super::super::handover::Ticket;
use super::super::wire::{self, Field, Value};
use super::*;

const TICKET: &[u8] = b"0123456789abcdef0123456789abcdef";

fn handover_waiting() -> Mutex<Handover> {
    let mut handover = Handover::default();
    let ticket = Ticket::new(TICKET).unwrap_or_else(|| panic!("not a ticket"));
    handover.put(
        ticket,
        Waiting {
            server: GameServer {
                host: "game.example.com".into(),
                port: 5555,
            },
            build: Some("3.7.13.17".into()),
        },
        Instant::now().into_std(),
    );
    Mutex::new(handover)
}

/// The client's first game frame: `request = 4 { id = 1, Any = 2 { url = 1, value = 2 { ticket = 1, language = 2
/// } } }` (inferred, `main:docs/client-game.md`, 3.7.13.17).
fn first(ticket: &[u8]) -> Vec<u8> {
    let message = |fields: &[Field<'_>]| {
        let mut out = Vec::new();
        wire::encode(fields, &mut out);
        out
    };
    let authentication = message(&[
        Field {
            number: 1,
            value: Value::Bytes(ticket),
        },
        Field {
            number: 2,
            value: Value::Bytes(b"fr"),
        },
    ]);
    let any = message(&[
        Field {
            number: 1,
            value: Value::Bytes(b"type.ankama.com/abc"),
        },
        Field {
            number: 2,
            value: Value::Bytes(&authentication),
        },
    ]);
    let request = message(&[
        Field {
            number: 1,
            value: Value::Varint(u64::MAX),
        },
        Field {
            number: 2,
            value: Value::Bytes(&any),
        },
    ]);
    let mut frame = Vec::new();
    frame::encode(
        &message(&[Field {
            number: 4,
            value: Value::Bytes(&request),
        }]),
        &mut frame,
    );
    frame
}

/// The client's end, the game server's end once the relay connected (with where it connected), and the relay's
/// result with how many times it said the connection opened.
type Relayed = (
    DuplexStream,
    tokio::sync::oneshot::Receiver<(GameServer, DuplexStream)>,
    tokio::task::JoinHandle<(bool, usize)>,
);

/// Relays a game connection over in-memory streams: the client's end, the game server's end (once connected) and
/// the relay's result; `connected` says where the relay connected.
fn game(handover: Mutex<Handover>) -> Relayed {
    game_reaching(handover, true, Arc::default())
}

/// The frames the relay tapped, in order, `None` where a side stopped being in frames.
type Tapped = Arc<Mutex<Vec<(Side, Option<Vec<u8>>)>>>;

/// As [`game`], with a game server that can be reached or not and the frames tapped kept in `tapped`; the relay's
/// result comes with how many times it said the connection opened.
fn game_reaching(handover: Mutex<Handover>, reachable: bool, tapped: Tapped) -> Relayed {
    let (client, client_side) = tokio::io::duplex(1 << 16);
    let (connected, server) = tokio::sync::oneshot::channel();
    let relay = tokio::spawn(async move {
        let tap = move |side, body: Option<&[u8]>| {
            tapped
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push((side, body.map(<[u8]>::to_vec)));
        };
        let mut opened = 0;
        let relayed = relay(
            client_side,
            &handover,
            |game| async move {
                if !reachable {
                    return None;
                }
                let (server, server_side) = tokio::io::duplex(1 << 16);
                let _ = connected.send((game, server));
                Some(server_side)
            },
            |_: &Waiting, _: BotFrames| {
                opened += 1;
                tap
            },
            |_| None,
        )
        .await;
        (relayed, opened)
    });
    (client, server, relay)
}

#[tokio::test(start_paused = true)]
async fn relays_the_first_frame_then_both_ways() {
    let (mut client, server, relay) = game(handover_waiting());
    let mut first = first(TICKET);
    // A second frame in the same read, as the client may send it at once.
    first.extend_from_slice(b"\x02hi");

    // Cut in two, as the network may cut it.
    client
        .write_all(&first[..20])
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    tokio::task::yield_now().await;
    client
        .write_all(&first[20..])
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    let (to, mut server) = server.await.unwrap_or_else(|error| panic!("{error}"));
    let mut received = vec![0; first.len()];
    // Bounded, so that a byte lost fails the test rather than hangs it.
    let read = tokio::time::timeout(Duration::from_secs(1), server.read_exact(&mut received)).await;
    assert!(matches!(read, Ok(Ok(_))), "{read:?}");
    server
        .write_all(b"from the game")
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    let mut answer = [0; 13];
    client
        .read_exact(&mut answer)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    drop(client);
    drop(server);

    assert_eq!(
        to,
        GameServer {
            host: "game.example.com".into(),
            port: 5555
        }
    );
    assert_eq!(received, first);
    assert_eq!(&answer, b"from the game");
    assert_eq!(relay.await.ok(), Some((true, 1)));
}

/// Reads exactly `count` bytes from `stream`, within a second, so that a byte lost fails the test rather than hangs
/// it.
async fn received(stream: &mut DuplexStream, count: usize) -> Vec<u8> {
    let mut bytes = vec![0; count];
    let read = tokio::time::timeout(Duration::from_secs(1), stream.read_exact(&mut bytes)).await;
    assert!(matches!(read, Ok(Ok(_))), "{read:?}");
    bytes
}

fn frames_of(bodies: &[&[u8]]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for body in bodies {
        frame::encode(body, &mut bytes);
    }
    bytes
}

fn tapped_from(tapped: &Tapped, side: Side) -> Vec<Vec<u8>> {
    tapped
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .iter()
        .filter(|(from, _)| *from == side)
        .filter_map(|(_, body)| body.clone())
        .collect()
}

/// How many times the tap heard that `side` stopped being in frames.
fn lost_from(tapped: &Tapped, side: Side) -> usize {
    let tapped = tapped.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    tapped
        .iter()
        .filter(|(from, body)| *from == side && body.is_none())
        .count()
}

#[tokio::test(start_paused = true)]
async fn taps_every_frame_both_ways_as_it_copies() {
    let tapped = Tapped::default();
    let (mut client, server, relay) = game_reaching(handover_waiting(), true, Arc::clone(&tapped));
    let first = first(TICKET);
    let large: Vec<u8> = (0..88_581_u32).map(|index| (index % 251) as u8).collect();
    let from_server = frames_of(&[b"accepted", &large, b""]);
    let from_client = frames_of(&[b"list", b"choose"]);

    client.write_all(&first).await.unwrap_or_else(|error| panic!("{error}"));
    let (_, mut server) = server.await.unwrap_or_else(|error| panic!("{error}"));
    let at_server = received(&mut server, first.len()).await;
    // The server's bytes in writes that cut frames anywhere, the client's in one.
    let reading = tokio::spawn(async move {
        let at_client = received(&mut client, 8 + 1 + 88_581 + 3 + 1).await;
        (client, at_client)
    });
    for chunk in from_server.chunks(1_000) {
        server.write_all(chunk).await.unwrap_or_else(|error| panic!("{error}"));
    }
    let (mut client, at_client) = reading.await.unwrap_or_else(|error| panic!("{error}"));
    client
        .write_all(&from_client)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    let rest = received(&mut server, from_client.len()).await;
    drop(client);
    drop(server);

    assert_eq!(relay.await.ok(), Some((true, 1)));
    assert_eq!(at_server, first);
    assert_eq!(at_client, from_server);
    assert_eq!(rest, from_client);
    let header = frame::header(&first).ok().flatten().map_or(0, |(header, _)| header);
    assert_eq!(
        tapped_from(&tapped, Side::Client),
        vec![first[header..].to_vec(), b"list".to_vec(), b"choose".to_vec()]
    );
    assert_eq!(
        tapped_from(&tapped, Side::Server),
        vec![b"accepted".to_vec(), large, Vec::new()]
    );
}

#[tokio::test(start_paused = true)]
async fn a_stream_no_longer_in_frames_stops_the_tap_not_the_copy() {
    let tapped = Tapped::default();
    let (mut client, server, relay) = game_reaching(handover_waiting(), true, Arc::clone(&tapped));
    let first = first(TICKET);
    let mut from_server = frames_of(&[b"accepted"]);
    from_server.extend_from_slice(&[0xff; 6]);
    from_server.extend_from_slice(&frames_of(&[b"after"]));

    client.write_all(&first).await.unwrap_or_else(|error| panic!("{error}"));
    let (_, mut server) = server.await.unwrap_or_else(|error| panic!("{error}"));
    received(&mut server, first.len()).await;
    server
        .write_all(&from_server)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    let at_client = received(&mut client, from_server.len()).await;
    server
        .write_all(&frames_of(&[b"later"]))
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    let later = received(&mut client, 6).await;
    client
        .write_all(&frames_of(&[b"still"]))
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    let still = received(&mut server, 6).await;
    drop(client);
    drop(server);

    assert_eq!(relay.await.ok(), Some((true, 1)));
    assert_eq!(at_client, from_server);
    assert_eq!(later, frames_of(&[b"later"]));
    assert_eq!(still, frames_of(&[b"still"]));
    assert_eq!(tapped_from(&tapped, Side::Server), vec![b"accepted".to_vec()]);
    assert_eq!(tapped_from(&tapped, Side::Client).len(), 2);
    assert_eq!(
        (lost_from(&tapped, Side::Server), lost_from(&tapped, Side::Client)),
        (1, 0)
    );
}

#[tokio::test]
async fn writes_each_read_before_the_tap_sees_it() {
    let (mut from, from_side) = tokio::io::duplex(1 << 16);
    let (to_side, mut to) = tokio::io::duplex(1 << 16);
    let frame = frames_of(&[b"read"]);
    from.write_all(&frame).await.unwrap_or_else(|error| panic!("{error}"));

    // A tap that fails on the first frame: the bytes must already be on their way.
    let pumped = tokio::spawn(pump(
        from_side,
        to_side,
        Some(Frames::default()),
        None::<Bot<fn(&[u8])>>,
        |_| {},
        |_: Option<&[u8]>| panic!("tapped"),
    ))
    .await;

    assert!(pumped.is_err(), "the tap was not reached");
    assert_eq!(received(&mut to, frame.len()).await, frame);
}

#[tokio::test]
async fn records_every_read_of_both_sides_the_first_included() {
    let folder = std::env::temp_dir().join(format!("d3b-game-capture-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let recording = Recording { folder: folder.clone() };
    let handover = handover_waiting();
    let (mut client, client_side) = tokio::io::duplex(1 << 16);
    let (mut server, server_side) = tokio::io::duplex(1 << 16);
    let first = first(TICKET);
    let from_server = frames_of(&[b"accepted"]);
    let from_client = frames_of(&[b"list"]);

    let relay = tokio::spawn(async move {
        relay(
            client_side,
            &handover,
            |_| async move { Some(server_side) },
            |_: &Waiting, _: BotFrames| |_, _: Option<&[u8]>| {},
            |waiting: &Waiting| {
                let build = waiting.build.as_deref();
                Some(recording.start(&waiting.server, build, std::time::SystemTime::UNIX_EPOCH, 1))
            },
        )
        .await
    });
    client.write_all(&first).await.unwrap_or_else(|error| panic!("{error}"));
    received(&mut server, first.len()).await;
    server
        .write_all(&from_server)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    received(&mut client, from_server.len()).await;
    client
        .write_all(&from_client)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    received(&mut server, from_client.len()).await;
    drop(client);
    drop(server);
    let relayed = relay.await.ok();

    let path = folder.join("3.7.13.17-0-1.d3bcap");
    let capture = super::super::capture::read(&std::fs::read(&path).unwrap_or_default());
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(relayed, Some(true));
    let records = capture.unwrap_or_else(|error| panic!("{error}")).records;
    let side = |client: bool| -> Vec<u8> {
        records
            .iter()
            .filter_map(|record| match (record, client) {
                (super::super::capture::Record::FromClient(bytes), true)
                | (super::super::capture::Record::FromServer(bytes), false) => Some(bytes.clone()),
                _ => None,
            })
            .flatten()
            .collect()
    };
    assert_eq!(side(true), [first, from_client].concat());
    assert_eq!(side(false), from_server);
}

#[tokio::test(start_paused = true)]
async fn a_side_that_ends_ends_its_way_only() {
    let (mut client, server, relay) = game(handover_waiting());
    let first = first(TICKET);

    client.write_all(&first).await.unwrap_or_else(|error| panic!("{error}"));
    let (_, mut server) = server.await.unwrap_or_else(|error| panic!("{error}"));
    received(&mut server, first.len()).await;
    server.shutdown().await.unwrap_or_else(|error| panic!("{error}"));
    let mut rest = Vec::new();
    let ended = tokio::time::timeout(Duration::from_secs(1), client.read_to_end(&mut rest)).await;
    client
        .write_all(&frames_of(&[b"after"]))
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    let after = received(&mut server, 6).await;
    let open = !relay.is_finished();
    client.shutdown().await.unwrap_or_else(|error| panic!("{error}"));
    let mut last = Vec::new();
    let closed = tokio::time::timeout(Duration::from_secs(1), server.read_to_end(&mut last)).await;

    assert!(matches!(ended, Ok(Ok(0))), "{ended:?}");
    assert_eq!(after, frames_of(&[b"after"]));
    assert!(open, "the client's way ended with the server's");
    assert!(matches!(closed, Ok(Ok(0))), "{closed:?}");
    assert_eq!(relay.await.ok(), Some((true, 1)));
}

#[tokio::test]
async fn closes_a_connection_with_no_waiting_ticket() {
    let (mut client, server, relay) = game(handover_waiting());

    client
        .write_all(&first(b"fedcba9876543210fedcba9876543210"))
        .await
        .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(relay.await.ok(), Some((false, 0)));
    assert!(server.await.is_err(), "it connected somewhere");
    let mut rest = Vec::new();
    assert_eq!(client.read_to_end(&mut rest).await.ok(), Some(0));
}

#[tokio::test]
async fn a_ticket_is_taken_once() {
    let handover = handover_waiting();
    let first = first(TICKET);
    let taken = handover
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take_from(&first[1..], Instant::now().into_std());
    assert!(taken.is_some());
    let (mut client, _server, relay) = game(handover);

    client.write_all(&first).await.unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(relay.await.ok(), Some((false, 0)));
}

#[tokio::test(start_paused = true)]
async fn closes_a_connection_whose_first_frame_does_not_come_in_time() {
    let (mut client, _server, relay) = game(handover_waiting());
    let first = first(TICKET);

    client
        .write_all(&first[..10])
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    // Five seconds, as docs/relay.md says, written out so that the test pins it.
    tokio::time::sleep(Duration::from_millis(4_999)).await;
    assert!(!relay.is_finished(), "closed before five seconds");
    tokio::time::sleep(Duration::from_millis(2)).await;
    assert!(relay.is_finished(), "still open after five seconds");

    assert_eq!(relay.await.ok(), Some((false, 0)));
}

#[tokio::test(start_paused = true)]
async fn closes_a_connection_whose_game_server_cannot_be_reached() {
    let (mut client, _server, relay) = game_reaching(handover_waiting(), false, Arc::default());

    client
        .write_all(&first(TICKET))
        .await
        .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(relay.await.ok(), Some((false, 0)));
    let mut rest = Vec::new();
    assert_eq!(client.read_to_end(&mut rest).await.ok(), Some(0));
}

#[tokio::test]
async fn accepts_a_first_frame_of_exactly_the_limit() {
    let mut bytes = Vec::new();
    wire::write_varint(FIRST_FRAME_LIMIT as u64, &mut bytes);
    bytes.resize(bytes.len() + FIRST_FRAME_LIMIT, 0);
    let (mut client, mut relay_side) = tokio::io::duplex(1 << 20);

    client.write_all(&bytes).await.unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(
        first_frame(&mut relay_side).await.map(|read| read.len()),
        Some(bytes.len())
    );
}

#[tokio::test(start_paused = true)]
async fn closes_what_is_not_a_frame() {
    let (mut client, _server, relay) = game(handover_waiting());

    client
        .write_all(&[0xff; 6])
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    // At once, not when the first frame's time is up.
    tokio::time::sleep(Duration::from_millis(1)).await;

    assert!(relay.is_finished());
    assert_eq!(relay.await.ok(), Some((false, 0)));
}

#[tokio::test(start_paused = true)]
async fn closes_a_first_frame_too_large() {
    let (mut client, _server, relay) = game(handover_waiting());
    let mut header = Vec::new();
    wire::write_varint(FIRST_FRAME_LIMIT as u64 + 1, &mut header);

    client
        .write_all(&header)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    // At once, not when the first frame's time is up.
    tokio::time::sleep(Duration::from_millis(1)).await;

    assert!(relay.is_finished());
    assert_eq!(relay.await.ok(), Some((false, 0)));
}

/// A game connection relayed over in-memory streams past its first frame, sent in one read with `after`, and
/// recorded to `recording` if given: the client's end, the game server's end, the connection's [`BotFrames`] and
/// the relay's result.
async fn relayed_with_bot(
    recording: Option<Recording>,
    after: &[u8],
) -> (DuplexStream, DuplexStream, BotFrames, tokio::task::JoinHandle<bool>) {
    let handover = handover_waiting();
    let (mut client, client_side) = tokio::io::duplex(1 << 16);
    let (mut server, server_side) = tokio::io::duplex(1 << 16);
    let (given, bot) = tokio::sync::oneshot::channel();
    let relay = tokio::spawn(async move {
        relay(
            client_side,
            &handover,
            |_| async move { Some(server_side) },
            |_: &Waiting, bot: BotFrames| {
                let _ = given.send(bot);
                |_, _: Option<&[u8]>| {}
            },
            |waiting: &Waiting| {
                let recording = recording?;
                let build = waiting.build.as_deref();
                Some(recording.start(&waiting.server, build, std::time::SystemTime::UNIX_EPOCH, 1))
            },
        )
        .await
    });
    let first = [first(TICKET).as_slice(), after].concat();
    client.write_all(&first).await.unwrap_or_else(|error| panic!("{error}"));
    received(&mut server, first.len()).await;
    let bot = tokio::time::timeout(Duration::from_secs(1), bot).await;
    let bot = bot
        .ok()
        .and_then(Result::ok)
        .unwrap_or_else(|| panic!("no bot frames given"));
    (client, server, bot, relay)
}

/// Lets the relay's tasks take what was given them; time is paused, so this sleeps nothing.
async fn settle() {
    tokio::time::sleep(Duration::from_millis(10)).await;
}

/// Whether `server` gets nothing more within 100 ms.
async fn nothing_more(server: &mut DuplexStream) -> bool {
    let mut byte = [0; 1];
    tokio::time::timeout(Duration::from_millis(100), server.read(&mut byte))
        .await
        .is_err()
}

#[tokio::test(start_paused = true)]
async fn a_frame_of_the_bot_s_between_the_client_s_goes_at_once() {
    let (mut client, mut server, bot, relay) = relayed_with_bot(None, &[]).await;

    let sent = bot.send(frames_of(&[b"walk"]));
    let walk = received(&mut server, 5).await;
    client
        .write_all(&frames_of(&[b"list"]))
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    let list = received(&mut server, 5).await;
    drop((client, server));

    assert_eq!(sent, Ok(()));
    assert_eq!(walk, frames_of(&[b"walk"]));
    assert_eq!(list, frames_of(&[b"list"]));
    assert!(matches!(
        tokio::time::timeout(Duration::from_secs(1), relay).await,
        Ok(Ok(true))
    ));
}

#[tokio::test(start_paused = true)]
async fn a_frame_of_the_bot_s_waits_for_the_client_s_frame_in_progress_only() {
    let (mut client, mut server, bot, relay) = relayed_with_bot(None, &[]).await;
    let ours = frames_of(&[b"a frame of the client's"]);
    let (begun, rest) = ours.split_at(7);
    let next = frames_of(&[b"next"]);

    client.write_all(begun).await.unwrap_or_else(|error| panic!("{error}"));
    let at_first = received(&mut server, begun.len()).await;
    let sent = bot.send(frames_of(&[b"walk"]));
    settle().await;
    let held = nothing_more(&mut server).await;
    client
        .write_all(&[rest, next.as_slice()].concat())
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    let then = received(&mut server, rest.len() + 5 + next.len()).await;
    drop((client, server));

    assert_eq!(sent, Ok(()));
    assert_eq!(at_first, begun);
    assert!(held, "the bot's frame went inside the client's");
    assert_eq!(then, [rest, frames_of(&[b"walk"]).as_slice(), next.as_slice()].concat());
    assert!(matches!(
        tokio::time::timeout(Duration::from_secs(1), relay).await,
        Ok(Ok(true))
    ));
}

// Real time: the capture's writer is a blocking task, which paused time would not wait for.
#[tokio::test]
async fn the_bot_s_frames_are_recorded_where_they_went() {
    use super::super::capture::Record::{FromBot, FromClient};

    let folder = std::env::temp_dir().join(format!("d3b-game-capture-bot-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let recording = Recording { folder: folder.clone() };
    let (mut client, mut server, bot, relay) = relayed_with_bot(Some(recording), &[]).await;
    let ours = frames_of(&[b"choose", b"list"]);

    client
        .write_all(&ours[..3])
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    received(&mut server, 3).await;
    let sent = bot.send(frames_of(&[b"walk"]));
    settle().await;
    client
        .write_all(&ours[3..])
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    received(&mut server, ours.len() - 3 + 5).await;
    drop((client, server));
    let relayed = tokio::time::timeout(Duration::from_secs(1), relay).await;

    let path = folder.join("3.7.13.17-0-1.d3bcap");
    let capture = super::super::capture::read(&std::fs::read(&path).unwrap_or_default());
    let _ = std::fs::remove_dir_all(&folder);
    assert_eq!(sent, Ok(()));
    assert!(matches!(relayed, Ok(Ok(true))));
    let records = capture.unwrap_or_else(|error| panic!("{error}")).records;
    assert_eq!(
        records[1..],
        [
            FromClient(ours[..3].to_vec()),
            FromClient(ours[3..7].to_vec()),
            FromBot(frames_of(&[b"walk"])),
            FromClient(ours[7..].to_vec()),
        ]
    );
}

#[tokio::test(start_paused = true)]
async fn refuses_what_is_not_one_whole_frame() {
    let (client, server, bot, _relay) = relayed_with_bot(None, &[]).await;

    let frames = [vec![], vec![3, b'a'], frames_of(&[b"one", b"two"]), vec![0xff; 6]];
    let refused = frames.map(|frame| bot.send(frame));
    drop((client, server));

    assert_eq!(refused, [Err(BotFrameRefused::NotAFrame); 4]);
}

#[tokio::test(start_paused = true)]
async fn refuses_a_frame_while_too_many_wait_then_once_the_connection_closed() {
    let (mut client, mut server, bot, relay) = relayed_with_bot(None, &[]).await;
    client
        .write_all(&[9, b'h'])
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    received(&mut server, 2).await;

    let mut taken = 0;
    let mut full = None;
    for _ in 0..=2 * BOT_WAITING {
        match bot.send(frames_of(&[b"walk"])) {
            Ok(()) => taken += 1,
            Err(refused) => {
                full = Some(refused);
                break;
            }
        }
        settle().await;
    }
    drop((client, server));
    let ended = tokio::time::timeout(Duration::from_secs(1), relay).await;
    let closed = bot.send(frames_of(&[b"walk"]));

    assert_eq!(full, Some(BotFrameRefused::Full));
    assert_eq!(
        taken,
        2 * BOT_WAITING,
        "held while the client's frame is in progress, then waiting"
    );
    assert!(matches!(ended, Ok(Ok(true))));
    assert_eq!(closed, Err(BotFrameRefused::Closed));
}

#[tokio::test(start_paused = true)]
async fn a_client_no_longer_in_frames_closes_the_bot_s_way_not_the_copy() {
    let (mut client, mut server, bot, relay) = relayed_with_bot(None, &[]).await;
    client
        .write_all(&[0x80])
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    received(&mut server, 1).await;
    let waiting = bot.send(frames_of(&[b"walk"]));
    settle().await;

    client
        .write_all(&[0xff; 5])
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    let copied = received(&mut server, 5).await;
    settle().await;
    let after = bot.send(frames_of(&[b"walk"]));
    let dropped = nothing_more(&mut server).await;
    drop((client, server));

    assert_eq!(waiting, Ok(()));
    assert_eq!(copied, [0xff; 5]);
    assert_eq!(after, Err(BotFrameRefused::Closed));
    assert!(dropped, "a frame of the bot's went into bytes no longer in frames");
    assert!(matches!(
        tokio::time::timeout(Duration::from_secs(1), relay).await,
        Ok(Ok(true))
    ));
}

#[tokio::test(start_paused = true)]
async fn the_bot_s_frames_held_still_go_once_its_way_is_dropped() {
    let (mut client, mut server, bot, relay) = relayed_with_bot(None, &[]).await;
    let ours = frames_of(&[b"a frame of the client's"]);
    let (begun, rest) = ours.split_at(7);

    client.write_all(begun).await.unwrap_or_else(|error| panic!("{error}"));
    received(&mut server, begun.len()).await;
    let sent = bot.send(frames_of(&[b"walk"]));
    settle().await;
    drop(bot);
    settle().await;
    client.write_all(rest).await.unwrap_or_else(|error| panic!("{error}"));
    let then = received(&mut server, rest.len() + 5).await;
    drop((client, server));

    assert_eq!(sent, Ok(()));
    assert_eq!(then, [rest, frames_of(&[b"walk"]).as_slice()].concat());
    assert!(matches!(
        tokio::time::timeout(Duration::from_secs(1), relay).await,
        Ok(Ok(true))
    ));
}

#[tokio::test(start_paused = true)]
async fn a_client_whose_first_read_is_no_longer_frames_takes_none_of_the_bot_s() {
    let (client, server, bot, relay) = relayed_with_bot(None, &[0x80; 6]).await;
    settle().await;

    let refused = bot.send(frames_of(&[b"walk"]));
    drop((client, server));

    assert_eq!(refused, Err(BotFrameRefused::Closed));
    assert!(matches!(
        tokio::time::timeout(Duration::from_secs(1), relay).await,
        Ok(Ok(true))
    ));
}
