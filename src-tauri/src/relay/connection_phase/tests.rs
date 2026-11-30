use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream};

use super::*;

const TICKET: &[u8] = b"0123456789abcdef0123456789ABCDEF";

fn message(fields: &[Field<'_>]) -> Vec<u8> {
    encoded(fields)
}

fn bytes(number: u32, value: &[u8]) -> Field<'_> {
    Field {
        number,
        value: Value::Bytes(value),
    }
}

fn framed(body: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    frame::encode(body, &mut out);
    out
}

fn packed(ports: &[u64]) -> Vec<u8> {
    let mut out = Vec::new();
    for &port in ports {
        wire::write_varint(port, &mut out);
    }
    out
}

/// The server's answer to the selection, shaped as on 3.7.13.17, with `success` holding `fields`.
fn answer_with(fields: &[Field<'_>]) -> Vec<u8> {
    let success = message(fields);
    let selection = message(&[bytes(1, &success)]);
    let response = message(&[bytes(1, b"7"), bytes(4, &selection)]);
    message(&[bytes(2, &response)])
}

fn answer() -> Vec<u8> {
    let ports = packed(&[5555, 443]);
    answer_with(&[bytes(1, TICKET), bytes(2, b"game.example.com"), bytes(3, &ports)])
}

fn selection_request() -> Vec<u8> {
    let selection = message(&[Field {
        number: 1,
        value: Value::Varint(42),
    }]);
    let request = message(&[bytes(1, b"3"), bytes(4, &selection)]);
    message(&[bytes(1, &request)])
}

/// The client's identification, its version at path 1.3.5 as on 3.7.13.17.
fn identification_of(version: &[u8]) -> Vec<u8> {
    let identification = message(&[bytes(1, b"device"), bytes(3, b"fr"), bytes(5, version)]);
    let request = message(&[bytes(1, b"1"), bytes(3, &identification)]);
    message(&[bytes(1, &request)])
}

fn identification() -> Vec<u8> {
    identification_of(b"3.7.13.17")
}

/// The parts of a rewritten answer: its ticket, host and ports.
fn read_answer(frame: &[u8]) -> (Vec<u8>, String, Vec<u16>) {
    let (header, body) = frame::header(frame)
        .unwrap_or_else(|error| panic!("{error}"))
        .unwrap_or_else(|| panic!("not a whole frame"));
    assert_eq!(frame.len(), header + body);
    let response = whole(only(&frame[header..], 2).unwrap_or_default()).unwrap_or_default();
    assert_eq!(response[0], bytes(1, b"7"));
    let selection = bytes_of(&response, 4).unwrap_or_default();
    let success = whole(only(selection, 1).unwrap_or_default()).unwrap_or_default();
    let [
        Field {
            value: Value::Bytes(ticket),
            ..
        },
        Field {
            value: Value::Bytes(host),
            ..
        },
        Field {
            value: Value::Bytes(ports),
            ..
        },
    ] = success.as_slice()
    else {
        panic!("not an answer: {success:?}");
    };
    (
        ticket.to_vec(),
        String::from_utf8_lossy(host).into_owned(),
        packed_ports(ports).unwrap_or_default(),
    )
}

#[test]
fn rewrites_the_answer_to_the_relays_game_port() {
    let handover = Mutex::new(Handover::default());

    let rewritten = rewrite_selection(
        &answer(),
        &handover,
        Some("3.7.13.17".into()),
        std::time::Instant::now(),
    )
    .unwrap_or_else(|| panic!("not rewritten"));

    assert_eq!(
        read_answer(&rewritten),
        (TICKET.to_vec(), "127.0.13.59".to_owned(), vec![5556])
    );
    let first_frame = message(&[bytes(1, TICKET)]);
    let waiting = handover
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take_from(&first_frame, std::time::Instant::now());
    assert_eq!(
        waiting,
        Some(Waiting {
            server: GameServer {
                host: "game.example.com".into(),
                port: 5555
            },
            build: Some("3.7.13.17".into())
        })
    );
}

#[test]
fn leaves_an_answer_of_another_shape() {
    let ports = packed(&[5555]);
    let short = b"0123456789abcdef";
    for body in [
        answer_with(&[bytes(1, short), bytes(2, b"game.example.com"), bytes(3, &ports)]),
        answer_with(&[bytes(1, TICKET), bytes(2, b"game_server"), bytes(3, &ports)]),
        answer_with(&[bytes(1, TICKET), bytes(2, b"game.example.com"), bytes(3, &packed(&[0]))]),
        answer_with(&[
            bytes(1, TICKET),
            bytes(2, b"game.example.com"),
            bytes(3, &packed(&[65_536])),
        ]),
        answer_with(&[bytes(1, TICKET), bytes(2, b"game.example.com"), bytes(3, &[])]),
        answer_with(&[
            bytes(1, TICKET),
            bytes(2, b"game.example.com"),
            bytes(3, &ports),
            bytes(4, b"x"),
        ]),
        answer_with(&[bytes(2, b"game.example.com"), bytes(1, TICKET), bytes(3, &ports)]),
        message(&[bytes(
            2,
            &message(&[bytes(1, b"7"), bytes(4, &message(&[bytes(2, b"\x01")]))]),
        )]),
        identification(),
        Vec::new(),
    ] {
        let handover = Mutex::new(Handover::default());

        assert_eq!(
            rewrite_selection(&body, &handover, None, std::time::Instant::now()),
            None,
            "{body:?}"
        );
        assert_eq!(
            handover.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len(),
            0
        );
    }
}

/// A field whose length is written in two bytes where one is enough: read as the same value, but not encoded
/// back to the same bytes.
fn padded(number: u32, value: &[u8]) -> Vec<u8> {
    let length = u8::try_from(value.len()).ok().filter(|&length| length < 0x80);
    let length = length.unwrap_or_else(|| panic!("a value of one length byte"));
    let mut out = Vec::new();
    wire::write_varint(u64::from(number) << 3 | 2, &mut out);
    out.extend_from_slice(&[length | 0x80, 0x00]);
    out.extend_from_slice(value);
    out
}

#[test]
fn leaves_an_answer_not_written_minimally_at_any_level() {
    let ports = packed(&[5555, 443]);
    let ticket = bytes(1, TICKET);
    let host = bytes(2, b"game.example.com");
    let ports = bytes(3, &ports);
    let success = message(&[ticket, host, ports]);
    let selection = message(&[bytes(1, &success)]);
    let response = message(&[bytes(1, b"7"), bytes(4, &selection)]);

    let mut padded_success = padded(1, TICKET);
    padded_success.extend_from_slice(&message(&[host, ports]));
    let padded_selection = padded(1, &success);
    let mut padded_response = message(&[bytes(1, b"7")]);
    padded_response.extend_from_slice(&padded(4, &selection));
    for body in [
        message(&[bytes(
            2,
            &message(&[bytes(1, b"7"), bytes(4, &message(&[bytes(1, &padded_success)]))]),
        )]),
        message(&[bytes(2, &message(&[bytes(1, b"7"), bytes(4, &padded_selection)]))]),
        message(&[bytes(2, &padded_response)]),
        padded(2, &response),
    ] {
        let handover = Mutex::new(Handover::default());

        assert_eq!(
            rewrite_selection(&body, &handover, None, std::time::Instant::now()),
            None,
            "{body:?}"
        );
        assert_eq!(
            handover.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len(),
            0
        );
    }
    // The same answer written minimally is rewritten: only the padding stops it.
    let handover = Mutex::new(Handover::default());
    assert!(
        rewrite_selection(
            &message(&[bytes(2, &response)]),
            &handover,
            None,
            std::time::Instant::now()
        )
        .is_some()
    );
}

#[test]
fn reads_the_clients_build_from_its_identification() {
    assert_eq!(client_version(&identification()).as_deref(), Some("3.7.13.17"));
    assert_eq!(client_version(&identification_of(b"4")).as_deref(), Some("4"));
}

#[test]
fn reads_no_build_but_digits_and_dots_at_its_path() {
    let longest = "11".to_owned() + &".1".repeat(15);
    let long = longest.clone() + "1";
    let request = message(&[bytes(1, b"1"), bytes(4, &message(&[bytes(5, b"3.7.13.17")]))]);
    let mut padded_request = message(&[bytes(1, b"1")]);
    padded_request.extend_from_slice(&padded(3, &message(&[bytes(5, b"3.7.13.17")])));
    let mut padded_identification = message(&[bytes(1, b"device")]);
    padded_identification.extend_from_slice(&padded(5, b"3.7.13.17"));
    let twice = message(&[bytes(5, b"3.7.13.17"), bytes(5, b"3.7.13.18")]);
    for body in [
        identification_of(b""),
        identification_of(b"../3.7.13.17"),
        identification_of(b"3.7.13.17 "),
        identification_of(b"3..13.17"),
        identification_of(b".3.7"),
        identification_of(b"3.7."),
        identification_of(long.as_bytes()),
        identification_of(&[0xff]),
        message(&[bytes(1, &request)]),
        message(&[bytes(1, &padded_request)]),
        message(&[bytes(1, &message(&[bytes(1, b"1"), bytes(3, &padded_identification)]))]),
        message(&[bytes(1, &message(&[bytes(1, b"1"), bytes(3, &twice)]))]),
        selection_request(),
        answer(),
        Vec::new(),
    ] {
        assert_eq!(client_version(&body), None, "{body:?}");
    }
    assert_eq!(client_version(&identification_of(longest.as_bytes())), Some(longest));
}

#[test]
fn knows_the_selection_request() {
    assert!(is_selection_request(&selection_request()));
    assert!(!is_selection_request(&identification()));
    assert!(!is_selection_request(&answer()));
    assert!(!is_selection_request(&[0xff]));
}

/// A connection phase relayed over in-memory streams: the client's end and the server's end.
fn phase() -> (DuplexStream, DuplexStream, tokio::task::JoinHandle<(Handed, usize)>) {
    let (client, client_side) = tokio::io::duplex(1 << 16);
    let (server, server_side) = tokio::io::duplex(1 << 16);
    let relay = tokio::spawn(async move {
        let handover = Mutex::new(Handover::default());
        let handed = relay(client_side, server_side, &handover).await;
        let waiting = handover.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len();
        (handed, waiting)
    });
    (client, server, relay)
}

async fn read_exactly(stream: &mut DuplexStream, length: usize) -> Vec<u8> {
    let mut bytes = vec![0; length];
    stream
        .read_exact(&mut bytes)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    bytes
}

async fn send(stream: &mut DuplexStream, bytes: &[u8]) {
    stream.write_all(bytes).await.unwrap_or_else(|error| panic!("{error}"));
}

#[tokio::test]
async fn relays_the_phase_and_rewrites_only_the_answer() {
    let (mut client, mut server, relay) = phase();
    let identification = framed(&identification());
    let identified = framed(&message(&[bytes(2, &message(&[bytes(1, b"1"), bytes(3, b"account")]))]));
    let request = framed(&selection_request());
    let answer = framed(&answer());

    send(&mut client, &identification).await;
    assert_eq!(read_exactly(&mut server, identification.len()).await, identification);
    send(&mut server, &identified).await;
    assert_eq!(read_exactly(&mut client, identified.len()).await, identified);
    send(&mut client, &request).await;
    assert_eq!(read_exactly(&mut server, request.len()).await, request);
    // The answer comes cut in two reads, as the network may cut it.
    send(&mut server, &answer[..10]).await;
    tokio::task::yield_now().await;
    send(&mut server, &answer[10..]).await;
    server.shutdown().await.unwrap_or_else(|error| panic!("{error}"));
    let mut received = Vec::new();
    client
        .read_to_end(&mut received)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    drop(client);

    assert_eq!(read_answer(&received).1, "127.0.13.59");
    assert_eq!(relay.await.ok(), Some((Handed::Over, 1)));
}

/// The build handed over with the ticket, once a client chose a server in one read after identifying itself with
/// `identifications`.
async fn build_handed_over(identifications: &[Vec<u8>]) -> Option<Option<String>> {
    let (mut client, client_side) = tokio::io::duplex(1 << 16);
    let (mut server, server_side) = tokio::io::duplex(1 << 16);
    let handover = Mutex::new(Handover::default());
    let talk = async move {
        let mut requests: Vec<u8> = identifications.iter().flat_map(|body| framed(body)).collect();
        requests.extend_from_slice(&framed(&selection_request()));
        send(&mut client, &requests).await;
        read_exactly(&mut server, requests.len()).await;
        send(&mut server, &framed(&answer())).await;
        server.shutdown().await.unwrap_or_else(|error| panic!("{error}"));
        let _ = client.read_to_end(&mut Vec::new()).await;
    };
    let (handed, ()) = tokio::join!(relay(client_side, server_side, &handover), talk);
    assert_eq!(handed, Handed::Over);
    let first_frame = message(&[bytes(1, TICKET)]);
    handover
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take_from(&first_frame, std::time::Instant::now())
        .map(|waiting| waiting.build)
}

#[tokio::test]
async fn hands_the_clients_build_over_with_its_ticket() {
    assert_eq!(
        build_handed_over(&[identification()]).await,
        Some(Some("3.7.13.17".into()))
    );
}

#[tokio::test]
async fn hands_over_no_build_when_the_client_named_none() {
    assert_eq!(build_handed_over(&[]).await, Some(None));
}

#[tokio::test]
async fn hands_over_the_first_build_named() {
    let identifications = [identification_of(b"3.7.13.17"), identification_of(b"3.7.14.1")];

    assert_eq!(
        build_handed_over(&identifications).await,
        Some(Some("3.7.13.17".into()))
    );
}

#[tokio::test]
async fn an_answer_before_any_selection_passes_untouched() {
    let (mut client, mut server, relay) = phase();
    let answer = framed(&answer());

    send(&mut server, &answer).await;
    server.shutdown().await.unwrap_or_else(|error| panic!("{error}"));
    let mut received = Vec::new();
    client
        .read_to_end(&mut received)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    drop(client);

    assert_eq!(received, answer);
    assert_eq!(relay.await.ok(), Some((Handed::NotAsked, 0)));
}

#[tokio::test]
async fn an_answer_not_understood_passes_untouched() {
    let (mut client, mut server, relay) = phase();
    let request = framed(&selection_request());
    let error = framed(&message(&[bytes(
        2,
        &message(&[bytes(1, b"3"), bytes(4, &message(&[bytes(2, b"\x02")]))]),
    )]));

    send(&mut client, &request).await;
    read_exactly(&mut server, request.len()).await;
    send(&mut server, &error).await;
    server.shutdown().await.unwrap_or_else(|error| panic!("{error}"));
    let mut received = Vec::new();
    client
        .read_to_end(&mut received)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    drop(client);

    assert_eq!(received, error);
    assert_eq!(relay.await.ok(), Some((Handed::NotUnderstood, 0)));
}

#[test]
fn never_connects_back_to_this_machine() {
    for address in ["127.0.13.59:5555", "[::1]:5555", "[::ffff:127.0.13.59]:5555"] {
        assert!(
            is_loopback(&address.parse().unwrap_or_else(|error| panic!("{error}"))),
            "{address}"
        );
    }
    assert!(!is_loopback(
        &"203.0.113.7:5555".parse().unwrap_or_else(|error| panic!("{error}"))
    ));
}

#[tokio::test(start_paused = true)]
async fn a_silence_before_the_selection_holds_nothing() {
    let (mut client, mut server, relay) = phase();
    let identified = framed(&message(&[bytes(2, &message(&[bytes(1, b"1"), bytes(3, b"account")]))]));
    let request = framed(&selection_request());
    let answer = framed(&answer());

    send(&mut server, &identified).await;
    assert_eq!(read_exactly(&mut client, identified.len()).await, identified);
    // The player takes two minutes to choose a server.
    tokio::time::sleep(Duration::from_secs(120)).await;
    send(&mut client, &request).await;
    read_exactly(&mut server, request.len()).await;
    send(&mut server, &answer).await;
    server.shutdown().await.unwrap_or_else(|error| panic!("{error}"));
    let mut received = Vec::new();
    client
        .read_to_end(&mut received)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    drop(client);

    assert_eq!(read_answer(&received).1, "127.0.13.59");
    assert_eq!(relay.await.ok(), Some((Handed::Over, 1)));
}

#[tokio::test(start_paused = true)]
async fn the_hold_starts_again_with_each_frame() {
    let (mut client, mut server, relay) = phase();
    let identified = framed(&message(&[bytes(2, &message(&[bytes(1, b"1"), bytes(3, b"account")]))]));
    let request = framed(&selection_request());
    let answer = framed(&answer());
    let mut both = identified.clone();
    both.extend_from_slice(&answer[..10]);

    send(&mut client, &request).await;
    read_exactly(&mut server, request.len()).await;
    send(&mut server, &identified[..5]).await;
    tokio::time::sleep(Duration::from_millis(4_900)).await;
    send(&mut server, &both[5..]).await;
    tokio::time::sleep(Duration::from_millis(600)).await;
    send(&mut server, &answer[10..]).await;
    server.shutdown().await.unwrap_or_else(|error| panic!("{error}"));
    let mut received = Vec::new();
    client
        .read_to_end(&mut received)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    drop(client);

    assert_eq!(&received[..identified.len()], identified);
    assert_eq!(read_answer(&received[identified.len()..]).1, "127.0.13.59");
    assert_eq!(relay.await.ok().map(|(handed, _)| handed), Some(Handed::Over));
}

#[tokio::test]
async fn bytes_after_the_answer_pass_too() {
    let (mut client, mut server, relay) = phase();
    let request = framed(&selection_request());
    let mut answer_and_more = framed(&answer());
    answer_and_more.extend_from_slice(b"\x03abc");

    send(&mut client, &request).await;
    read_exactly(&mut server, request.len()).await;
    send(&mut server, &answer_and_more).await;
    server.shutdown().await.unwrap_or_else(|error| panic!("{error}"));
    let mut received = Vec::new();
    client
        .read_to_end(&mut received)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    drop(client);

    let mut expected =
        rewrite_selection(&answer(), &Mutex::default(), None, std::time::Instant::now()).unwrap_or_default();
    expected.extend_from_slice(b"\x03abc");
    assert_eq!(received, expected);
    assert_eq!(relay.await.ok().map(|(handed, _)| handed), Some(Handed::Over));
}

#[tokio::test]
async fn a_frame_too_large_to_hold_passes_at_once() {
    let (mut client, mut server, relay) = phase();
    let request = framed(&selection_request());
    let mut header = Vec::new();
    wire::write_varint(HOLD_LIMIT as u64 + 1, &mut header);

    send(&mut client, &request).await;
    read_exactly(&mut server, request.len()).await;
    send(&mut server, &header).await;
    send(&mut server, b"start").await;

    // Passed as it came, without waiting for the rest.
    let early = tokio::time::timeout(Duration::from_millis(100), read_exactly(&mut client, header.len() + 5)).await;
    assert!(early.is_ok(), "held");
    drop(server);
    drop(client);
    assert_eq!(relay.await.ok().map(|(handed, _)| handed), Some(Handed::NotUnderstood));
}

/// Whether both ends see the relay close, within a second of paused time, though neither closed its side.
async fn closed_both_ways(client: &mut DuplexStream, server: &mut DuplexStream) -> bool {
    let mut rest = Vec::new();
    let client_closed = tokio::time::timeout(Duration::from_secs(1), client.read_to_end(&mut rest)).await;
    let server_closed = tokio::time::timeout(Duration::from_secs(1), server.read_to_end(&mut rest)).await;
    matches!(client_closed, Ok(Ok(_))) && matches!(server_closed, Ok(Ok(_))) && rest.is_empty()
}

#[tokio::test(start_paused = true)]
async fn a_server_length_that_is_not_a_frames_closes_the_connection() {
    let (mut client, mut server, relay) = phase();

    send(&mut server, &[0x80; 5]).await;

    assert!(closed_both_ways(&mut client, &mut server).await);
    assert!(relay.await.is_ok());
}

#[tokio::test(start_paused = true)]
async fn a_client_length_that_is_not_a_frames_closes_the_connection() {
    let (mut client, mut server, relay) = phase();

    send(&mut client, &[0x80; 5]).await;

    assert!(closed_both_ways(&mut client, &mut server).await);
    assert!(relay.await.is_ok());
}

#[tokio::test(start_paused = true)]
async fn a_frame_not_whole_in_time_passes_as_it_came() {
    let (mut client, mut server, relay) = phase();
    let request = framed(&selection_request());
    let answer = framed(&answer());

    send(&mut client, &request).await;
    read_exactly(&mut server, request.len()).await;
    send(&mut server, &answer[..10]).await;
    // Five seconds, as docs/relay.md says, written out so that the test pins it: nothing before, all after.
    let early = tokio::time::timeout(Duration::from_millis(4_999), read_exactly(&mut client, 10)).await;
    assert!(early.is_err(), "passed before five seconds");
    tokio::time::sleep(Duration::from_millis(2)).await;

    // Already there once the hold is over: the paused clock would otherwise move on to whenever they come.
    let held = tokio::time::timeout(Duration::from_millis(1), read_exactly(&mut client, 10)).await;
    assert_eq!(held.ok().as_deref(), Some(&answer[..10]));
    send(&mut server, &answer[10..]).await;
    assert_eq!(read_exactly(&mut client, answer.len() - 10).await, &answer[10..]);
    drop(server);
    drop(client);
    assert_eq!(relay.await.ok().map(|(handed, _)| handed), Some(Handed::NotUnderstood));
}

#[tokio::test]
async fn a_frame_that_is_not_a_message_passes_untouched() {
    let (mut client, mut server, relay) = phase();
    let request = framed(&selection_request());
    let garbage = framed(&[0xff; 12]);

    send(&mut client, &request).await;
    read_exactly(&mut server, request.len()).await;
    send(&mut server, &garbage).await;
    server.shutdown().await.unwrap_or_else(|error| panic!("{error}"));
    let mut received = Vec::new();
    client
        .read_to_end(&mut received)
        .await
        .unwrap_or_else(|error| panic!("{error}"));
    drop(client);

    assert_eq!(received, garbage);
    assert_eq!(relay.await.ok(), Some((Handed::NotUnderstood, 0)));
}
