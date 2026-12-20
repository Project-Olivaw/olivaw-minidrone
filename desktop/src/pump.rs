//! One turn of the loop that joins a transport, the session and the recorder. The window calls
//! it every frame; the headless check and the tests call it with their own clock.

use crate::record::Recorder;
use crate::session::Session;
use crate::transport::{Event, Transport};

/// Send what the session queued and write down what it noted. Without a transport the frames
/// are dropped: there is nobody to send them to.
pub fn flush(
    transport: Option<&mut dyn Transport>,
    session: &mut Session,
    recorder: Option<&mut Recorder>,
    now_ms: u64,
) {
    let frames = session.take_outbox();
    if let Some(transport) = transport {
        for frame in &frames {
            transport.send(frame);
        }
    }
    let journal = session.take_journal();
    if let Some(recorder) = recorder {
        for (kind, text) in journal {
            recorder.event(now_ms, kind, &text);
        }
    }
}

/// Receive, let the session act on the time, send.
pub fn pump(
    transport: &mut dyn Transport,
    session: &mut Session,
    mut recorder: Option<&mut Recorder>,
    now_ms: u64,
) {
    for event in transport.poll() {
        if let (Event::Reply(mini_proto::Reply::Telemetry(t)), Some(r)) = (&event, recorder.as_deref_mut()) {
            r.telemetry(now_ms, t);
        }
        session.on_event(now_ms, event);
    }
    session.tick(now_ms);
    flush(Some(transport), session, recorder, now_ms);
}
