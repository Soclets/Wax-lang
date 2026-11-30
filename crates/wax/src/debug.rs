//! Wax's debugger (D202 to D205): it speaks DAP (the Debug Adapter Protocol, LSP's counterpart for debugging), so
//! VS Code and most other editors can drive it, and it's part of Wax's library, off unless a host turns it on.
//!
//! A host turns it on by making a [`Debugger`] on a connection to the editor, standard input and output as `wax
//! debug` does, or a TCP port as a game does ([`Debugger::listen`]), and loading the script with
//! [`crate::Script::load_for_debugger`]. That script is compiled with a mark at each statement's start, where the
//! debugger decides whether it pauses; a script loaded otherwise has none and pays nothing.
//!
//! - **A breakpoint pauses only its own script** (D203): the debugger waits on the thread running it, and a paused
//!   script spends no steps, since its budget counts work, not time (D14).
//! - **Only `mut` names can be changed** while paused, to values an `=` there would accept (D204).
//! - **Stepping back** (D205): while debugging, every door's answer is recorded. Going back stops the run, and the host
//!   runs the script again from its start, as [`Debugger::begin_run`] says, with the doors' recorded answers in
//!   place of the doors, quietly, up to the earlier statement, where it pauses. D50 makes the run the same.

use std::io::{BufRead, Write};
use std::sync::{Arc, Mutex, mpsc};

use crate::check::types::{Type, TypeId};
use crate::compile::bytecode::{DebugName, DebugPlace, DebugSite};
use crate::host::Value;
use crate::json::{Json, object, read_message, write_message};
use crate::vm::debug::{DebugAction, DebugView};
use crate::vm::machine::{DoorAnswer, DoorCaller, Stop};

/// How a paused script moves on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Mode {
    #[default]
    Run,
    /// The editor asked to pause: the next statement pauses.
    Pause,
    StepIn,
    /// Pauses at the next statement with at most this many calls running.
    StepOver(usize),
    /// Pauses at the next statement with fewer than this many calls running.
    StepOut(usize),
}

/// What a variables reference names, in the current pause.
#[derive(Clone, Copy, Debug)]
enum Reference {
    /// A frame's own names, counting frames from the innermost.
    Frame(usize),
    /// The top-level names shared with procedures.
    TopLevel,
}

#[derive(Default)]
struct State {
    /// The next number for a message the debugger sends.
    seq: u64,
    /// The lines with breakpoints, counting from 1.
    breakpoints: Vec<u32>,
    mode: Mode,
    /// How many statements this run has started.
    events: u64,
    /// When running again after stepping back: the statement to pause at.
    target: Option<u64>,
    /// Set by stepping back: the statement to run again up to.
    rewind_to: Option<u64>,
    /// The statements this run paused at for a breakpoint, for going back to the last one.
    breakpoint_events: Vec<u64>,
    /// Every door's answer while debugging, in order (D205).
    record: Vec<DoorAnswer>,
    /// How many of `record` this run has used in place of the doors.
    replayed: usize,
    /// The editor has disconnected.
    ended: bool,
    references: Vec<Reference>,
    /// The script's name, and the file it's in, for the editor.
    name: String,
    path: Option<String>,
}

struct Shared {
    incoming: Mutex<mpsc::Receiver<Json>>,
    outgoing: Mutex<Box<dyn Write + Send>>,
    state: Mutex<State>,
}

/// What an editor asked to run, once it has said everything before running (DAP's `launch` or `attach`).
#[derive(Clone, Debug, Default)]
pub struct Launch {
    /// `launch`'s `program`: the script's file, for `wax debug`.
    pub program: Option<String>,
    /// The request's arguments, as the editor sent them.
    pub arguments: Json,
}

/// Wax's debugger, connected to one editor, for one script (D202).
#[derive(Clone)]
pub struct Debugger {
    shared: Arc<Shared>,
}

impl std::fmt::Debug for Debugger {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Debugger").finish_non_exhaustive()
    }
}

/// A DAP response's body when nothing more is said.
fn empty() -> Json {
    object([])
}

impl Debugger {
    /// A debugger reading the editor's DAP messages from `input` and writing to `output`, as `wax debug` does with its
    /// standard input and output.
    pub fn new(input: impl BufRead + Send + 'static, output: impl Write + Send + 'static) -> Debugger {
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let mut input = input;
            while let Ok(Some(message)) = read_message(&mut input) {
                if sender.send(message).is_err() {
                    break;
                }
            }
        });
        Debugger {
            shared: Arc::new(Shared {
                incoming: Mutex::new(receiver),
                outgoing: Mutex::new(Box::new(output)),
                state: Mutex::new(State::default()),
            }),
        }
    }

    /// A debugger an editor connects to on a TCP port of this machine, as a game turns it on (D202): waits for the
    /// editor to connect.
    ///
    /// # Errors
    ///
    /// When the port can't be listened on, or the connection fails.
    pub fn listen(port: u16) -> std::io::Result<Debugger> {
        let listener = std::net::TcpListener::bind(("127.0.0.1", port))?;
        let (stream, _) = listener.accept()?;
        let reading = std::io::BufReader::new(stream.try_clone()?);
        Ok(Debugger::new(reading, stream))
    }

    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        match self.shared.state.lock() {
            Ok(state) => state,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    fn send(&self, mut message: Vec<(String, Json)>) {
        let seq = {
            let mut state = self.state();
            state.seq += 1;
            state.seq
        };
        message.insert(0, ("seq".to_owned(), Json::from(usize::try_from(seq).unwrap_or(usize::MAX))));
        let mut outgoing = match self.shared.outgoing.lock() {
            Ok(outgoing) => outgoing,
            Err(poisoned) => poisoned.into_inner(),
        };
        let _ = write_message(&mut *outgoing, &Json::Object(message));
    }

    fn respond(&self, request: &Json, body: Json) {
        self.send(vec![
            ("type".to_owned(), "response".into()),
            ("request_seq".to_owned(), request.get("seq").clone()),
            ("success".to_owned(), true.into()),
            ("command".to_owned(), request.get("command").clone()),
            ("body".to_owned(), body),
        ]);
    }

    fn refuse(&self, request: &Json, why: &str) {
        self.send(vec![
            ("type".to_owned(), "response".into()),
            ("request_seq".to_owned(), request.get("seq").clone()),
            ("success".to_owned(), false.into()),
            ("command".to_owned(), request.get("command").clone()),
            ("message".to_owned(), why.into()),
            ("body".to_owned(), object([("error", object([("id", 1u32.into()), ("format", why.into())]))])),
        ]);
    }

    /// Sends a DAP event.
    pub fn event(&self, event: &str, body: Json) {
        self.send(vec![
            ("type".to_owned(), "event".into()),
            ("event".to_owned(), event.into()),
            ("body".to_owned(), body),
        ]);
    }

    /// Shows text the script printed in the editor's debug console, as a door that shows text does.
    pub fn output(&self, text: &str) {
        self.event("output", object([("category", "stdout".into()), ("output", text.into())]));
    }

    fn receive(&self) -> Option<Json> {
        let incoming = match self.shared.incoming.lock() {
            Ok(incoming) => incoming,
            Err(poisoned) => poisoned.into_inner(),
        };
        incoming.recv().ok()
    }

    fn try_receive(&self) -> Option<Json> {
        let incoming = match self.shared.incoming.lock() {
            Ok(incoming) => incoming,
            Err(poisoned) => poisoned.into_inner(),
        };
        incoming.try_recv().ok()
    }

    /// Answers the editor until it has said everything before running: `initialize`, its breakpoints and
    /// `configurationDone`, and `launch` or `attach`.
    ///
    /// # Errors
    ///
    /// When the editor goes away first.
    pub fn start(&self) -> Result<Launch, String> {
        let mut launch: Option<Launch> = None;
        let mut configured = false;
        while launch.is_none() || !configured {
            let Some(request) = self.receive() else { return Err("the editor went away before running".to_owned()) };
            match request.get("command").text().unwrap_or("") {
                "initialize" => {
                    self.respond(
                        &request,
                        object([
                            ("supportsConfigurationDoneRequest", true.into()),
                            ("supportsSetVariable", true.into()),
                            // trace: D205
                            ("supportsStepBack", true.into()),
                            ("supportsEvaluateForHovers", true.into()),
                            ("supportsTerminateRequest", true.into()),
                        ]),
                    );
                    self.event("initialized", empty());
                }
                "launch" | "attach" => {
                    let arguments = request.get("arguments").clone();
                    let program = arguments.get("program").text().map(str::to_owned);
                    if let Some(program) = &program {
                        let mut state = self.state();
                        state.name = std::path::Path::new(program)
                            .file_name()
                            .map_or_else(|| program.clone(), |name| name.to_string_lossy().into_owned());
                        state.path = Some(program.clone());
                    }
                    launch = Some(Launch { program, arguments });
                    self.respond(&request, empty());
                }
                "configurationDone" => {
                    configured = true;
                    self.respond(&request, empty());
                }
                "disconnect" | "terminate" => {
                    self.respond(&request, empty());
                    return Err("the editor stopped before running".to_owned());
                }
                _ => self.answer_while_running(&request),
            }
        }
        Ok(launch.unwrap_or_default())
    }

    /// Sets the script's name and file, for a host that loads it itself rather than from a `launch`.
    pub fn set_script(&self, name: &str, path: Option<&str>) {
        let mut state = self.state();
        name.clone_into(&mut state.name);
        state.path = path.map(str::to_owned);
    }

    /// Starts a run of the script, from its start: the host calls this before loading the script, each time. After
    /// stepping back it's a run again, with the doors' recorded answers used in their place, up to the statement to
    /// pause at (D205).
    pub fn begin_run(&self) {
        let mut state = self.state();
        state.events = 0;
        state.replayed = 0;
        state.target = state.rewind_to.take();
        state.breakpoint_events.clear();
        if state.target.is_some() {
            state.mode = Mode::Run;
        }
    }

    /// Whether the run just ended because the editor stepped back, so the host runs the script again from its start.
    #[must_use]
    pub fn wants_another_run(&self) -> bool {
        let state = self.state();
        state.rewind_to.is_some() && !state.ended
    }

    /// Whether the editor has disconnected.
    #[must_use]
    pub fn ended(&self) -> bool {
        self.state().ended
    }

    /// Tells the editor the script has finished, with how it ended, and waits for it to disconnect.
    pub fn finish(&self, exit_code: i64) {
        self.event("exited", object([("exitCode", exit_code.into())]));
        self.event("terminated", empty());
        if self.ended() {
            return;
        }
        while let Some(request) = self.receive() {
            match request.get("command").text().unwrap_or("") {
                "disconnect" | "terminate" => {
                    self.respond(&request, empty());
                    return;
                }
                _ => self.answer_while_running(&request),
            }
        }
    }

    /// Answers what can be answered without the script paused.
    fn answer_while_running(&self, request: &Json) {
        match request.get("command").text().unwrap_or("") {
            "setBreakpoints" => self.set_breakpoints(request),
            "setExceptionBreakpoints" => self.respond(request, object([("breakpoints", Json::List(Vec::new()))])),
            "threads" => self.respond(request, self.threads()),
            "pause" => {
                self.state().mode = Mode::Pause;
                self.respond(request, empty());
            }
            "disconnect" | "terminate" => {
                self.state().ended = true;
                self.respond(request, empty());
            }
            command => self.refuse(request, &format!("`{command}` needs the script paused")),
        }
    }

    fn threads(&self) -> Json {
        let name = self.state().name.clone();
        object([("threads", Json::List(vec![object([("id", 1u32.into()), ("name", name.into())])]))])
    }

    fn set_breakpoints(&self, request: &Json) {
        let lines: Vec<u32> = request
            .at(&["arguments", "breakpoints"])
            .list()
            .iter()
            .filter_map(|breakpoint| breakpoint.get("line").count())
            .collect();
        let verified: Vec<Json> =
            lines.iter().map(|line| object([("verified", true.into()), ("line", (*line).into())])).collect();
        self.state().breakpoints = lines;
        self.respond(request, object([("breakpoints", Json::List(verified))]));
    }

    /// trace: D205. A door's answer: the recorded one, while running again up to an earlier statement, or the door's
    /// own, recorded.
    fn door(&self, doors: &dyn DoorCaller, door: u32, bits: &[u64], values: &mut Vec<Value>) -> DoorAnswer {
        {
            let mut state = self.state();
            if state.replayed < state.record.len() {
                let answer = state.record.get(state.replayed).cloned().unwrap_or(DoorAnswer::Plain(0));
                state.replayed += 1;
                values.clear();
                return answer;
            }
        }
        let answer = doors.call_door(door, bits, values);
        let mut state = self.state();
        state.record.push(answer.clone());
        state.replayed = state.record.len();
        answer
    }

    /// A statement starts: whether the script pauses here, and if so, answering the editor until it moves on.
    fn line(&self, view: &mut DebugView) -> DebugAction {
        let Some(info) = view.compiled.debug.clone() else { return DebugAction::Continue };
        let Some(site) = info.sites.get(view.site as usize) else { return DebugAction::Continue };
        let depth = view.frames.len();
        let reason = {
            let mut state = self.state();
            state.events += 1;
            if state.ended {
                return DebugAction::Rewind;
            }
            if let Some(target) = state.target {
                if state.events < target {
                    return DebugAction::Continue;
                }
                state.target = None;
                Some("step")
            } else {
                None
            }
        };
        let reason = if reason.is_some() {
            reason
        } else {
            {
                while let Some(request) = self.try_receive() {
                    self.answer_while_running(&request);
                }
                let mut state = self.state();
                if state.ended {
                    return DebugAction::Rewind;
                }
                match state.mode {
                    Mode::Pause => Some("pause"),
                    Mode::StepIn => Some("step"),
                    Mode::StepOver(at_most) if depth <= at_most => Some("step"),
                    Mode::StepOut(below) if depth < below => Some("step"),
                    _ if state.breakpoints.contains(&site.line) => {
                        let event = state.events;
                        state.breakpoint_events.push(event);
                        Some("breakpoint")
                    }
                    _ => None,
                }
            }
        };
        let Some(reason) = reason else { return DebugAction::Continue };
        self.pause(view, &info.sites, site, reason)
    }

    /// trace: D203. The script is paused: the editor looks at it, changes `mut` names, and moves it on.
    #[allow(clippy::too_many_lines)] // one case per DAP request a paused script answers
    fn pause(&self, view: &mut DebugView, sites: &[DebugSite], site: &DebugSite, reason: &str) -> DebugAction {
        self.state().references.clear();
        self.event(
            "stopped",
            object([("reason", reason.into()), ("threadId", 1u32.into()), ("allThreadsStopped", true.into())]),
        );
        let frames = frames_of(view, sites, site);
        loop {
            let Some(request) = self.receive() else {
                self.state().ended = true;
                return DebugAction::Rewind;
            };
            let arguments = request.get("arguments");
            match request.get("command").text().unwrap_or("") {
                "threads" => self.respond(&request, self.threads()),
                "stackTrace" => {
                    let (name, path) = {
                        let state = self.state();
                        (state.name.clone(), state.path.clone())
                    };
                    let source = match path {
                        Some(path) => object([("name", name.into()), ("path", path.into())]),
                        None => object([("name", name.into())]),
                    };
                    let shown: Vec<Json> = frames
                        .iter()
                        .enumerate()
                        .map(|(index, frame)| {
                            object([
                                ("id", index.into()),
                                ("name", frame.name(view).into()),
                                ("line", frame.site.line.into()),
                                ("column", 1u32.into()),
                                ("source", source.clone()),
                            ])
                        })
                        .collect();
                    self.respond(
                        &request,
                        object([("stackFrames", Json::List(shown)), ("totalFrames", frames.len().into())]),
                    );
                }
                "scopes" => {
                    let frame = arguments.get("frameId").count().unwrap_or(0) as usize;
                    let mut state = self.state();
                    state.references.push(Reference::Frame(frame));
                    let names = state.references.len();
                    let mut scopes = vec![object([
                        ("name", "Names".into()),
                        ("variablesReference", names.into()),
                        ("expensive", false.into()),
                    ])];
                    if !view.globals.is_empty() && frames.len() > 1 {
                        state.references.push(Reference::TopLevel);
                        scopes.push(object([
                            ("name", "Top level".into()),
                            ("variablesReference", state.references.len().into()),
                            ("expensive", false.into()),
                        ]));
                    }
                    drop(state);
                    self.respond(&request, object([("scopes", Json::List(scopes))]));
                }
                "variables" => {
                    let names = self.names_of(arguments, &frames);
                    let shown: Vec<Json> = names
                        .iter()
                        .map(|(name, base)| {
                            object([
                                ("name", name.name.clone().into()),
                                ("value", value_text(view, name, *base).into()),
                                ("type", view.compiled.types.written(name.type_id).into()),
                                ("variablesReference", 0u32.into()),
                            ])
                        })
                        .collect();
                    self.respond(&request, object([("variables", Json::List(shown))]));
                }
                "setVariable" => {
                    let wanted = arguments.get("name").text().unwrap_or("");
                    let names = self.names_of(arguments, &frames);
                    let found = names.iter().find(|(name, _)| name.name == wanted).cloned();
                    let changed = match found {
                        Some((name, base)) => set_value(view, &name, base, arguments.get("value").text().unwrap_or("")),
                        None => Err(format!("there's no `{wanted}` here")),
                    };
                    match changed {
                        Ok(value) => self.respond(&request, object([("value", value.into())])),
                        Err(why) => self.refuse(&request, &why),
                    }
                }
                "evaluate" => {
                    let wanted = arguments.get("expression").text().unwrap_or("").trim().to_owned();
                    let frame = arguments.get("frameId").count().unwrap_or(0) as usize;
                    let found = frames.get(frame).and_then(|frame| {
                        frame.site.names.iter().find(|name| name.name == wanted).map(|name| (name.clone(), frame.base))
                    });
                    match found {
                        Some((name, base)) => self.respond(
                            &request,
                            object([
                                ("result", value_text(view, &name, base).into()),
                                ("variablesReference", 0u32.into()),
                            ]),
                        ),
                        None => self.refuse(&request, &format!("there's no `{wanted}` here")),
                    }
                }
                "continue" => {
                    self.state().mode = Mode::Run;
                    self.respond(&request, object([("allThreadsContinued", true.into())]));
                    return DebugAction::Continue;
                }
                "next" => {
                    self.state().mode = Mode::StepOver(view.frames.len());
                    self.respond(&request, empty());
                    return DebugAction::Continue;
                }
                "stepIn" => {
                    self.state().mode = Mode::StepIn;
                    self.respond(&request, empty());
                    return DebugAction::Continue;
                }
                "stepOut" => {
                    self.state().mode = Mode::StepOut(view.frames.len());
                    self.respond(&request, empty());
                    return DebugAction::Continue;
                }
                "stepBack" | "reverseContinue" => {
                    let mut state = self.state();
                    let now = state.events;
                    if now <= 1 {
                        drop(state);
                        self.refuse(&request, "this is the script's first statement, so there's nothing before it");
                        continue;
                    }
                    // trace: D205. Back one statement, or back to the last breakpoint paused at before this one.
                    let to = if request.get("command").text() == Some("stepBack") {
                        now - 1
                    } else {
                        state.breakpoint_events.iter().copied().filter(|event| *event < now).max().unwrap_or(1)
                    };
                    state.rewind_to = Some(to);
                    state.mode = Mode::Run;
                    drop(state);
                    self.respond(&request, empty());
                    return DebugAction::Rewind;
                }
                "pause" => self.respond(&request, empty()),
                "disconnect" | "terminate" => {
                    self.state().ended = true;
                    self.respond(&request, empty());
                    return DebugAction::Rewind;
                }
                _ => self.answer_while_running(&request),
            }
        }
    }

    /// The names a `variables` or `setVariable` request's reference names, each with its frame's registers' start.
    fn names_of(&self, arguments: &Json, frames: &[PausedFrame]) -> Vec<(DebugName, usize)> {
        let reference = arguments.get("variablesReference").count().unwrap_or(0) as usize;
        let state = self.state();
        match state.references.get(reference.wrapping_sub(1)) {
            Some(Reference::Frame(frame)) => frames
                .get(*frame)
                .map(|frame| {
                    frame
                        .site
                        .names
                        .iter()
                        .filter(|name| {
                            frames.len() == 1
                                || frame.site.procedure.is_none()
                                || !matches!(name.place, DebugPlace::Global(_))
                        })
                        .map(|name| (name.clone(), frame.base))
                        .collect()
                })
                .unwrap_or_default(),
            Some(Reference::TopLevel) => frames
                .first()
                .map(|frame| {
                    frame
                        .site
                        .names
                        .iter()
                        .filter(|name| matches!(name.place, DebugPlace::Global(_)))
                        .map(|name| (name.clone(), frame.base))
                        .collect()
                })
                .unwrap_or_default(),
            None => Vec::new(),
        }
    }
}

/// A frame of a paused script: the statement it's at, and where its registers start.
#[derive(Clone)]
struct PausedFrame {
    site: DebugSite,
    base: usize,
}

impl PausedFrame {
    fn name(&self, view: &DebugView) -> String {
        match self.site.procedure {
            Some(procedure) => view
                .compiled
                .procedures
                .get(procedure as usize)
                .map_or_else(|| "?".to_owned(), |found| found.name.clone()),
            None => "top level".to_owned(),
        }
    }
}

/// The paused script's frames, innermost first: each call's statement is the last one started before the call.
fn frames_of(view: &DebugView, sites: &[DebugSite], site: &DebugSite) -> Vec<PausedFrame> {
    let mut frames = vec![PausedFrame { site: site.clone(), base: view.base }];
    for frame in view.frames.iter().rev() {
        let return_pc = u32::try_from(frame.return_pc()).unwrap_or(u32::MAX);
        let before = sites.partition_point(|known| known.pc < return_pc);
        if let Some(found) = before.checked_sub(1).and_then(|at| sites.get(at)) {
            frames.push(PausedFrame { site: found.clone(), base: frame.base() });
        }
    }
    frames
}

/// A name's value, written as a script's `{name}` shows it (D12).
fn value_text(view: &DebugView, name: &DebugName, base: usize) -> String {
    let types = &view.compiled.types;
    let slot = match name.place {
        DebugPlace::Register(register) => view.stack.get(base + usize::from(register)).copied(),
        DebugPlace::Global(global) => view.globals.get(usize::from(global)).copied(),
        DebugPlace::Fields(first) => {
            let Some(Type::Record(record)) = Some(types.get(name.type_id)) else { return "?".to_owned() };
            let Some(record) = types.records.get(*record as usize) else { return "?".to_owned() };
            let fields: Vec<String> = record
                .fields
                .iter()
                .enumerate()
                .map(|(index, (field, field_type))| {
                    let slot = view.stack.get(base + usize::from(first) + index).copied().unwrap_or(0);
                    let mut out = String::new();
                    let _ = crate::vm::show::show(
                        slot,
                        *field_type,
                        types,
                        view.heap,
                        &view.compiled.layouts,
                        4096,
                        &mut out,
                    );
                    format!("{field}: {out}")
                })
                .collect();
            return format!("{}[{}]", record.name, fields.join(", "));
        }
    };
    let Some(slot) = slot else { return "(not made yet)".to_owned() };
    let mut out = String::new();
    match crate::vm::show::show(slot, name.type_id, types, view.heap, &view.compiled.layouts, 4096, &mut out) {
        Ok(()) => out,
        Err(_) => "(not made yet)".to_owned(),
    }
}

/// trace: D204. Changes a `mut` name while paused, as an `=` there would: the value written as a script writes it,
/// of the name's type, units included, and within its limits.
fn set_value(view: &mut DebugView, name: &DebugName, base: usize, written: &str) -> Result<String, String> {
    if !name.mutable {
        return Err(format!("`{}` isn't `mut`, so it never changes (D2, D204)", name.name));
    }
    let types = std::sync::Arc::clone(&view.compiled.types);
    let wanted = types.written(name.type_id);
    let (base_type, limits, unit) = plain_type(&types, name.type_id);
    let written = written.trim();
    let (number, written_unit) = match written.split_once(' ') {
        Some((number, unit)) => (number, Some(unit.trim())),
        None => (written, None),
    };
    if written_unit != unit.as_deref() {
        return Err(match unit {
            Some(unit) => format!("`{}` is `{wanted}`, so its value is written with `{unit}`", name.name),
            None => format!("`{}` is `{wanted}`, which has no unit", name.name),
        });
    }
    let mismatch = || format!("this is not `{wanted}`, but `{}` is `{wanted}`", name.name);
    let bits = match base_type {
        Type::Int => number.replace('_', "").parse::<i64>().map(i64::cast_unsigned).map_err(|_| mismatch())?,
        Type::Float if number.contains('.') => {
            number.replace('_', "").parse::<f64>().map(f64::to_bits).map_err(|_| mismatch())?
        }
        Type::Bool => match number {
            "true" => 1,
            "false" => 0,
            _ => return Err(mismatch()),
        },
        Type::Text => {
            let inner = written.strip_prefix('"').and_then(|rest| rest.strip_suffix('"')).ok_or_else(mismatch)?;
            let text = crate::syntax::lexer::cook_text(inner);
            let handle =
                view.heap.new_text(&text, text.len()).map_err(|_| "the script's memory cap is reached".to_owned())?;
            let place = slot_of(view, name, base).ok_or_else(|| format!("`{}` isn't made yet", name.name))?;
            let old = std::mem::replace(place, handle);
            view.heap.release(old, &view.compiled.layouts);
            return Ok(value_text(view, name, base));
        }
        _ => return Err(format!("changing a `{wanted}` while paused isn't built yet (D204)")),
    };
    let bits = match limits {
        Some(limits) => crate::vm::machine::land(bits, &limits, 0).map_err(|(stop, _)| match stop {
            Stop::CheckFailed { what, .. } => what,
            _ => "this value doesn't fit its type".to_owned(),
        })?,
        None => bits,
    };
    let place = slot_of(view, name, base).ok_or_else(|| format!("`{}` isn't made yet", name.name))?;
    *place = bits;
    Ok(value_text(view, name, base))
}

/// The type under a name's limits and unit: the plain type, its limits, and its unit as a script writes it.
fn plain_type(
    types: &crate::check::types::TypeTable,
    id: TypeId,
) -> (Type, Option<crate::check::types::Limits>, Option<String>) {
    let mut limits = types.limits(id);
    let mut unit = None;
    let mut id = id;
    for _ in 0..4 {
        match types.get(id) {
            Type::Ranged { base, .. } => {
                limits = limits.or_else(|| types.limits(id));
                id = *base;
            }
            Type::Measured { base, unit: measured } => {
                unit = Some(types.unit_text(*measured));
                id = *base;
            }
            other => return (other.clone(), limits, unit),
        }
    }
    (types.get(id).clone(), limits, unit)
}

/// Where a name's value lives, to change it.
fn slot_of<'v>(view: &'v mut DebugView, name: &DebugName, base: usize) -> Option<&'v mut u64> {
    match name.place {
        DebugPlace::Register(register) => view.stack.get_mut(base + usize::from(register)),
        DebugPlace::Global(global) => view.globals.get_mut(usize::from(global)),
        DebugPlace::Fields(_) => None,
    }
}

/// The doors as a script compiled for the debugger calls them: each answer recorded, or the recorded one used, and
/// each statement's start handed to the debugger.
pub(crate) struct DebugCaller<'a> {
    pub doors: &'a dyn DoorCaller,
    pub debugger: &'a Debugger,
}

impl DoorCaller for DebugCaller<'_> {
    fn call_door(&self, door: u32, bits: &[u64], values: &mut Vec<Value>) -> DoorAnswer {
        self.debugger.door(self.doors, door, bits, values)
    }

    fn debug_line(&self, view: &mut DebugView) -> DebugAction {
        self.debugger.line(view)
    }
}
