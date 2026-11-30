//! Wax's debugger from a host's side (D202, D203): off unless the host turns it on, and a breakpoint pauses only its
//! own script.

use std::io::{BufReader, Read, Write};
use std::sync::mpsc;

use wax::compile::bytecode::Instruction;
use wax::debug::Debugger;
use wax::json::{Json, object, read_message, write_message};
use wax::{Doors, Limits, Script};

const LIMITS: Limits = Limits { steps: 1_000_000, memory: 16 * 1024 * 1024 };

/// One end of an in-memory pipe, standing for the editor's connection.
struct Incoming {
    receiver: mpsc::Receiver<Vec<u8>>,
    waiting: Vec<u8>,
}

impl Read for Incoming {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if self.waiting.is_empty() {
            match self.receiver.recv() {
                Ok(bytes) => self.waiting = bytes,
                Err(_) => return Ok(0),
            }
        }
        let count = buffer.len().min(self.waiting.len());
        buffer[..count].copy_from_slice(&self.waiting[..count]);
        self.waiting.drain(..count);
        Ok(count)
    }
}

struct Outgoing(mpsc::Sender<Vec<u8>>);

impl Write for Outgoing {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let _ = self.0.send(bytes.to_vec());
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn request(seq: u32, command: &str, arguments: Json) -> Json {
    object([("seq", seq.into()), ("type", "request".into()), ("command", command.into()), ("arguments", arguments)])
}

// trace: D202. A script loaded as usual has no debugger's marks: a game without the debugger pays nothing for it.
#[test]
fn d202_the_debugger_is_off_unless_the_host_turns_it_on() -> Result<(), Vec<wax::Message>> {
    let tree = wax::syntax::parser::parse("x: _ = 1\nshow_msg(\"{x}\")\n").map_err(|message| vec![message])?;
    let mut doors = Doors::new();
    doors.add("show_msg", |_text: String| {}).map_err(|message| vec![message])?;
    let program = wax::check::check(&tree, &doors.signatures(), &doors.types(), doors.unit_groups())?;
    let usual = wax::compile::compiler::compile(&program, &doors.signatures()).map_err(|message| vec![message])?;
    assert!(usual.debug.is_none());
    assert!(!usual.code.iter().any(|instruction| matches!(instruction, Instruction::DebugLine { .. })));
    let debugged =
        wax::compile::compiler::compile_for_debugger(&program, &doors.signatures()).map_err(|message| vec![message])?;
    assert_eq!(
        debugged.code.iter().filter(|instruction| matches!(instruction, Instruction::DebugLine { .. })).count(),
        2
    );
    Ok(())
}

// trace: D203. While one script is paused at a breakpoint, the host's other scripts carry on.
#[test]
fn d203_a_breakpoint_pauses_only_its_own_script() -> Result<(), wax::Error> {
    let (to_debugger, from_editor) = mpsc::channel::<Vec<u8>>();
    let (to_editor, from_debugger) = mpsc::channel::<Vec<u8>>();
    let debugger =
        Debugger::new(BufReader::new(Incoming { receiver: from_editor, waiting: Vec::new() }), Outgoing(to_editor));
    let mut editor_reads = BufReader::new(Incoming { receiver: from_debugger, waiting: Vec::new() });
    let send = |message: &Json| {
        let mut bytes = Vec::new();
        let _ = write_message(&mut bytes, message);
        let _ = to_debugger.send(bytes);
    };
    send(&request(1, "initialize", object([])));
    send(&request(2, "setBreakpoints", object([("breakpoints", Json::List(vec![object([("line", 2u32.into())])]))])));
    send(&request(3, "launch", object([])));
    send(&request(4, "configurationDone", object([])));
    let mut doors = Doors::new();
    assert!(doors.add("note", |_value: i64| {}).is_ok());
    let paused_thread = std::thread::spawn({
        let debugger = debugger.clone();
        let doors = doors.clone();
        move || -> Result<(), wax::Error> {
            assert!(debugger.start().is_ok());
            debugger.begin_run();
            let script =
                Script::load_for_debugger("paused.wax", "a: _ = 1\nnote(a)\nnote(a + 1)\n", &doors, LIMITS, &debugger)?;
            drop(script);
            Ok(())
        }
    });
    // Wait for the debugged script to pause.
    loop {
        let Ok(Some(message)) = read_message(&mut editor_reads) else { panic!("the debugger stopped") };
        if message.get("event").text() == Some("stopped") {
            break;
        }
    }
    // Another script, with the same doors, loads and runs to its end meanwhile.
    let other = Script::load(
        "other.wax",
        "mut total: _ = 0\nfor round from 1 to 1000\n    total = _ + round\nend\nnote(total)\n",
        &doors,
        LIMITS,
    )?;
    drop(other);
    send(&request(5, "continue", object([])));
    let finished = paused_thread.join();
    assert!(matches!(finished, Ok(Ok(()))), "{finished:?}");
    Ok(())
}
