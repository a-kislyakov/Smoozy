//! **Routing on a simulated conversation, with a fleet of listeners.** The
//! simulation keeps the observed ground of `Telegram` §3 and §5, as the
//! listener's own tests do: the newest ask wins; a pin is a stack and produces
//! an update carrying the pinned message; `getChat` reports **the most recent
//! pinned message by sending date**, as `Telegram` B13 quotes the page, and not
//! the one pinned last — until 2026-09-13's second sitting this stand-in
//! reported the one pinned last, and so could not show why the first live run
//! gathered only the holder's reply; a
//! tap arrives as a `callback_query` carrying its message and the button's
//! exact data.

#[cfg(test)]
mod on_a_simulated_conversation {
    use std::collections::{HashMap, HashSet};
    use std::sync::{Arc, Mutex, MutexGuard};
    use std::time::Duration;

    use serde_json::{json, Value};

    use crate::actions::a_stand_in::AStandInSupervisor;
    use crate::actions::{TheJobMessages, TheListenersAcknowledgement, TheOwnersActs, TheSubject};
    use crate::board::instructions::{admit, AKindOfEntry, AnAdmission, AnEntry, THE_DEFAULT_RESOLUTION_DEADLINE};
    use crate::job_messages::STOP_THIS_JOB;
    use crate::board::staleness::THE_READ_CADENCE;
    use crate::board::text::{what_is_pinned, TheBoard, WhatIsPinned, THE_HEAD};
    use crate::listener::{ActsOnAnInstruction, ReadsItsOwnClock, TheListener, TheSettings, WhatTheListenerIsHanded, WhoThisMachineIs};
    use crate::pacing::{TheSendQueue, Waits};
    use crate::routing::context::{the_owner_finds_the_subject_live, AnActionContextRecord, SENDING_A_FRAME};
    use crate::routing::gather::{AJobAsHeld, ReadsWhatThisMachineHolds, TheProgress};
    use crate::routing::typed::{A_BUTTON_THAT_EXPIRED, NOT_A_REQUEST, NO_JOB_TO_SEND_A_FRAME_FROM, TELEGRAM_IS_TOO_SLOW, WHICH_JOB};
    use crate::routing::{TheRouter, WhatTheRouterIsHanded};
    use crate::transport::{ReachesTelegram, TheClient, WhatACallCarries};
    use crate::worker_state::{InMemory, TheTelegramWorkersState};

    const CHAT: i64 = 4242;

    fn lock<T>(held: &Mutex<T>) -> MutexGuard<'_, T> {
        held.lock().unwrap_or_else(|p| p.into_inner())
    }

    #[derive(Default)]
    struct TheConversation {
        next_message: i64,
        next_update: i64,
        next_callback: i64,
        texts: HashMap<i64, String>,
        buttons: HashMap<i64, Value>,
        pins: Vec<i64>,
        updates: Vec<Value>,
        confirmed_below: i64,
        open_ask: Option<String>,
        refused_next: HashSet<String>,
        heard: Vec<(String, String, Value)>,
        /// Pinned-message lines written in the conversation: one per message
        /// going from unpinned to pinned (B19).
        lines: usize,
        /// **How many reads after an unpin report nothing pinned.** Set by a
        /// test to reproduce what the second live watch of 2026-09-14 most
        /// likely met: for about a second after an unpin, the service reported
        /// no pinned message while the board stayed pinned. Zero is the old
        /// stand-in.
        blind_reads_after_an_unpin: usize,
        blind_for: usize,
        /// Each message's spoiler as last sent or edited (B25).
        entities: HashMap<i64, Value>,
        /// **B25: where set, a pin update and `getChat` hand back the pinned
        /// message's text with no entity list**, which Telegram's pages do not
        /// promise either way. Unset, they carry it.
        reads_drop_the_marking: bool,
        /// **Sol's third check: where set, every read of the pin takes this
        /// long on the machines' clock**, and succeeds.
        reads_take: Option<(Arc<ItsClock>, Duration)>,
        /// **R16**: the taps each caller was handed and has not yet answered,
        /// and every answer made, by caller and tap.
        taps_owed: HashMap<String, Vec<String>>,
        answered: Vec<(String, String)>,
        /// **R16 as changed 2026-11-13**: the words each tap was answered with.
        answer_words: HashMap<String, String>,
        /// **`Telegram` R17 — the bot's command list as Telegram holds it.**
        commands: Value,
        /// The messages a `deleteMessage` took away, in order.
        deleted: Vec<i64>,
    }

    impl TheConversation {
        /// **`Telegram` R16, enforced by the stand-in: fails the test where a
        /// caller handed a tap from the proved conversation makes any other
        /// call before answering it, where an answer carries anything but the
        /// tap's identifier, or where a caller answers a tap it was not handed
        /// or answers one twice.** So a tap routed before it is answered, a tap
        /// answered by its owner rather than its receiver, and an answer to
        /// another conversation's tap all fail.
        fn the_taps_are_answered_first(&mut self, caller: &str, method: &str, fields: &Value) {
            let owed = self.taps_owed.entry(caller.to_string()).or_default();
            if method != "answerCallbackQuery" {
                assert!(owed.is_empty(), "R16: {caller} made a {method} call before answering the taps it was handed: {owed:?}");
                return;
            }
            // **R16 as changed 2026-11-13: the tap's identifier and a few
            // words**, within Telegram's 0-200 characters, and nothing else.
            let carried = fields.as_object().map_or(0, |f| f.len());
            let text = fields.get("text").and_then(Value::as_str).unwrap_or_default().to_string();
            assert!(
                carried == 2 && fields.get("callback_query_id").is_some() && !text.is_empty() && text.chars().count() <= 200,
                "R16: an answer carried other than the tap's identifier and its words: {fields}"
            );
            let id = fields["callback_query_id"].as_str().unwrap_or_default().to_string();
            let Some(at) = owed.iter().position(|o| *o == id) else {
                panic!("R16: {caller} answered tap {id}, which it was not handed or had already answered");
            };
            owed.remove(at);
            self.answer_words.insert(id.clone(), text);
            self.answered.push((caller.to_string(), id));
        }
        /// The taps from the proved conversation an ask hands a caller, which
        /// it has not already answered.
        fn owe_the_taps(&mut self, caller: &str, handed: &[Value]) {
            for update in handed {
                if update.pointer("/callback_query/message/chat/id").and_then(Value::as_i64) != Some(CHAT) {
                    continue;
                }
                let Some(id) = update.pointer("/callback_query/id").and_then(Value::as_str) else { continue };
                if self.answered.iter().any(|(c, i)| c == caller && i == id) {
                    continue;
                }
                let owed = self.taps_owed.entry(caller.to_string()).or_default();
                if !owed.iter().any(|o| o == id) {
                    owed.push(id.to_string());
                }
            }
        }
        /// **R16: nothing handed to this caller is left unanswered.**
        fn nothing_is_owed_by(&self, caller: &str) {
            let owed = self.taps_owed.get(caller);
            assert!(owed.is_none_or(Vec::is_empty), "R16: {caller} left taps unanswered: {owed:?}");
        }
        fn keep_the_marking(&mut self, id: i64, fields: &Value) {
            match fields.get("entities") {
                Some(entities) => self.entities.insert(id, entities.clone()),
                None => self.entities.remove(&id),
            };
        }
        /// The pinned message as a read hands it back.
        fn the_pinned_message(&self, id: i64) -> Value {
            let mut pinned = json!({ "message_id": id, "from": { "is_bot": true }, "text": self.texts[&id] });
            if let Some(entities) = self.entities.get(&id).filter(|_| !self.reads_drop_the_marking) {
                pinned["entities"] = entities.clone();
            }
            pinned
        }
    }

    struct Sim(Mutex<TheConversation>, Arc<ItsClock>);

    impl Sim {
        fn state(&self) -> MutexGuard<'_, TheConversation> {
            lock(&self.0)
        }
        fn an_update(&self, body: Value) -> i64 {
            let mut s = self.state();
            s.next_update += 1;
            let id = s.next_update;
            let mut update = body;
            update["update_id"] = json!(id);
            s.updates.push(update);
            id
        }
        fn the_user_types(&self, chat: i64, text: &str) -> i64 {
            self.an_update(json!({ "message": { "message_id": 90_000, "chat": { "id": chat }, "text": text } }))
        }
        fn the_user_replies(&self, to: i64, text: &str) -> i64 {
            self.an_update(json!({ "message": { "message_id": 90_001, "chat": { "id": CHAT }, "text": text,
                "reply_to_message": { "message_id": to } } }))
        }
        /// A reply typed with `/`, dated, as a command picked from the list.
        fn the_user_replies_with(&self, to: i64, text: &str, from_a_person: Option<bool>) -> i64 {
            let mut reply_to = json!({ "message_id": to });
            if let Some(person) = from_a_person {
                reply_to["from"] = json!({ "is_bot": !person });
            }
            let date = self.1.the_seconds_since_1970().unwrap();
            self.an_update(json!({ "message": { "message_id": 90_002, "chat": { "id": CHAT }, "text": text, "date": date,
                "reply_to_message": reply_to } }))
        }
        fn the_user_taps(&self, chat: i64, message: i64, data: &str) -> i64 {
            let callback = {
                let mut s = self.state();
                s.next_callback += 1;
                format!("cb{}", s.next_callback)
            };
            self.an_update(json!({ "callback_query": { "id": callback, "data": data,
                "message": { "message_id": message, "chat": { "id": chat } } } }))
        }
        fn a_message_from_the_bot(&self, text: &str) -> i64 {
            let mut s = self.state();
            s.next_message += 1;
            let id = s.next_message;
            s.texts.insert(id, text.to_string());
            id
        }
        /// What the bot said to the user: every text that is not a board or a
        /// machinery message, in order.
        fn said_to_the_user(&self) -> Vec<(i64, String)> {
            let s = self.state();
            let mut said: Vec<(i64, String)> =
                s.texts.iter().filter(|(_, t)| !t.starts_with(THE_HEAD)).map(|(id, t)| (*id, t.clone())).collect();
            said.sort();
            said
        }
        fn the_board_on_top(&self) -> Option<TheBoard> {
            let s = self.state();
            let top = s.pins.iter().max()?;
            match what_is_pinned(&json!({ "pinned_message": { "message_id": top, "from": { "is_bot": true }, "text": s.texts[top] } })) {
                WhatIsPinned::ABoard { board, .. } => Some(board),
                _ => None,
            }
        }
    }

    struct ACaller {
        name: String,
        sim: Arc<Sim>,
        /// How long every call takes on the fleet's clock, as a real line does.
        latency: Option<(Arc<ItsClock>, Duration)>,
    }

    fn refused(code: i64, description: &str) -> Result<String, String> {
        Ok(json!({ "ok": false, "error_code": code, "description": description }).to_string())
    }
    fn accepted(result: Value) -> Result<String, String> {
        Ok(json!({ "ok": true, "result": result }).to_string())
    }

    /// **`Telegram` B24, enforced by the stand-in: fails the test where a
    /// machinery send or any pin would notify, or a message for the user would
    /// not.** Every pin, and every board or machinery message (B2, B10 — both
    /// open with B23's head, which is how the stand-in tells them apart),
    /// carries `disable_notification`; what is composed for the user carries
    /// none unless it is an on-demand R10 card reference.
    fn the_silence_is_right(method: &str, fields: &Value) {
        let silent = fields.get("disable_notification") == Some(&json!(true));
        match method {
            "pinChatMessage" => assert!(silent, "a pin was sent without disable_notification: {fields}"),
            "sendMessage" if fields["text"].as_str().is_some_and(|t| t.starts_with(THE_HEAD)) => {
                assert!(silent, "a machinery message was sent with its notification: {fields}")
            }
            // R16 as changed 2026-11-13: *Already answered.* alone goes
            // without a sound.
            "sendMessage" if fields["text"].as_str().is_some_and(|t| t.ends_with("\nAlready answered.")) => {
                assert!(silent, "Already answered. was sent with a sound: {fields}")
            }
            "sendMessage" if fields["text"].as_str().is_some_and(|t| t.ends_with("Tap the reply above to open the live job message.")) => {
                assert!(silent && fields["reply_parameters"]["message_id"].is_i64(), "a card reference needs a silent native reply");
            }
            "sendMessage" => assert!(
                fields.get("disable_notification").is_none(),
                "a message for the user was sent silently: {fields}"
            ),
            _ => {}
        }
    }

    impl ReachesTelegram for ACaller {
        fn call(&self, method: &str, carries: &WhatACallCarries, _: Duration) -> Result<String, String> {
            let fields = match carries {
                WhatACallCarries::Fields(f) => Value::Object(f.clone()),
                _ => json!({}),
            };
            if let Some((clock, took)) = &self.latency {
                *lock(&clock.0) += *took;
            }
            if method == "getChat" {
                let slow = self.sim.state().reads_take.clone();
                if let Some((clock, took)) = slow {
                    *lock(&clock.0) += took;
                }
            }
            let mut s = self.sim.state();
            s.heard.push((self.name.clone(), method.to_string(), fields.clone()));
            s.the_taps_are_answered_first(&self.name, method, &fields);
            let id = fields.get("message_id").and_then(Value::as_i64).unwrap_or(0);
            the_silence_is_right(method, &fields);
            // `Telegram` B25: every board and machinery send or edit carries its
            // spoiler after the head, and nothing for the user carries one.
            crate::board::text::tests::the_spoiler_is_right(method, &fields);
            match method {
                "sendMessage" => {
                    if let Some(reply_to) = fields.pointer("/reply_parameters/message_id").and_then(Value::as_i64) {
                        if !s.texts.contains_key(&reply_to) {
                            return refused(400, "Bad Request: message to be replied not found");
                        }
                    }
                    s.next_message += 1;
                    let id = s.next_message;
                    s.texts.insert(id, fields["text"].as_str().unwrap().to_string());
                    s.keep_the_marking(id, &fields);
                    if let Some(markup) = fields.get("reply_markup") {
                        s.buttons.insert(id, markup.clone());
                    }
                    accepted(json!({ "message_id": id, "date": 1_730_000_000 + id }))
                }
                "editMessageText" => {
                    if !s.texts.contains_key(&id) {
                        return refused(400, "Bad Request: message to edit not found");
                    }
                    s.texts.insert(id, fields["text"].as_str().unwrap().to_string());
                    s.keep_the_marking(id, &fields);
                    if let Some(markup) = fields.get("reply_markup") {
                        s.buttons.insert(id, markup.clone());
                    }
                    // Telegram's clock here is a send's `date`: the newest
                    // message's (`Telegram` C1d as changed 2026-11-13).
                    accepted(json!({ "message_id": id, "date": 1_730_000_000 + id, "edit_date": 1_730_000_000 + s.next_message }))
                }
                "pinChatMessage" => {
                    if !s.texts.contains_key(&id) {
                        return refused(400, "Bad Request: message to pin not found");
                    }
                    if !s.pins.contains(&id) {
                        let pinned = s.the_pinned_message(id);
                        s.pins.push(id);
                        // B19: a line in the conversation only here.
                        s.lines += 1;
                        s.next_update += 1;
                        let update = s.next_update;
                        s.updates.push(json!({ "update_id": update, "message": { "message_id": 50_000 + update, "chat": { "id": CHAT },
                            "pinned_message": pinned } }));
                    }
                    accepted(json!(true))
                }
                "unpinChatMessage" => {
                    if s.pins.contains(&id) {
                        s.blind_for = s.blind_reads_after_an_unpin;
                    }
                    s.pins.retain(|p| *p != id);
                    accepted(json!(true))
                }
                "getChat" if s.blind_for > 0 => {
                    s.blind_for -= 1;
                    accepted(json!({ "id": CHAT }))
                }
                "getChat" => match s.pins.iter().max() {
                    Some(top) => accepted(json!({ "id": CHAT, "pinned_message": s.the_pinned_message(*top) })),
                    None => accepted(json!({ "id": CHAT })),
                },
                "getUpdates" => {
                    if s.refused_next.remove(&self.name) {
                        return refused(409, "Conflict: terminated by other getUpdates request; make sure that only one bot instance is running");
                    }
                    if let Some(open) = s.open_ask.clone().filter(|o| *o != self.name) {
                        s.refused_next.insert(open);
                    }
                    s.open_ask = Some(self.name.clone());
                    if let Some(offset) = fields.get("offset").and_then(Value::as_i64) {
                        s.confirmed_below = s.confirmed_below.max(offset);
                    }
                    let below = s.confirmed_below;
                    let waiting: Vec<Value> = s.updates.iter().filter(|u| u["update_id"].as_i64().unwrap() >= below).cloned().collect();
                    s.owe_the_taps(&self.name, &waiting);
                    accepted(Value::Array(waiting))
                }
                "getWebhookInfo" => accepted(json!({ "url": "" })),
                "getMyCommands" => accepted(if s.commands.is_null() { json!([]) } else { s.commands.clone() }),
                "setMyCommands" => {
                    s.commands = fields["commands"].clone();
                    accepted(json!(true))
                }
                "editMessageReplyMarkup" => {
                    s.buttons.insert(id, fields["reply_markup"].clone());
                    accepted(json!(true))
                }
                // A bot's own message, never a pinned one (B18), and only
                // what the plan lets go once settled (R16 as changed
                // 2026-11-13).
                "deleteMessage" => {
                    assert!(!s.pins.contains(&id), "B18: pinned message {id} was asked to be deleted");
                    if s.texts.remove(&id).is_none() {
                        return refused(400, "Bad Request: message to delete not found");
                    }
                    s.buttons.remove(&id);
                    s.deleted.push(id);
                    accepted(json!(true))
                }
                _ => accepted(json!(true)),
            }
        }
    }

    struct ItsClock(Mutex<Duration>);
    impl ReadsItsOwnClock for ItsClock {
        fn now(&self) -> Duration {
            *lock(&self.0)
        }
        fn the_moment(&self) -> String {
            format!("t+{}", lock(&self.0).as_secs())
        }
        /// The machines' clock moves on by the pause, as it would.
        fn pause(&self, how_long: Duration) {
            *lock(&self.0) += how_long;
        }
        fn the_seconds_since_1970(&self) -> Option<u64> {
            Some(1_730_000_000 + lock(&self.0).as_secs())
        }
    }

    struct NoWaits;
    impl Waits for NoWaits {
        fn wait(&self, _: Duration) {}
    }

    /// **The jobs a machine holds, and — for `Telegram` R13b — whether its
    /// queue is paused**: nothing, as an older program says, until a test
    /// sets it.
    #[derive(Clone, Default)]
    struct Jobs(Arc<Mutex<Vec<AJobAsHeld>>>, Arc<Mutex<Option<bool>>>);
    impl ReadsWhatThisMachineHolds for Jobs {
        fn the_jobs(&self) -> Vec<AJobAsHeld> {
            lock(&self.0).clone()
        }
        fn the_queue_is_paused(&self) -> Option<bool> {
            *lock(&self.1)
        }
    }

    type Acted = Arc<Mutex<Vec<(String, AnEntry)>>>;

    struct RecordsActs {
        machine: String,
        recorded: HashSet<String>,
        acted: Acted,
        jobs: Jobs,
    }
    impl ActsOnAnInstruction for RecordsActs {
        fn act_once(&mut self, entry: &AnEntry) -> Result<(), String> {
            if !self.recorded.insert(entry.operation.clone()) {
                return Ok(());
            }
            let jobs = self.jobs.clone();
            assert!(the_owner_finds_the_subject_live(entry, &|s| jobs.the_live_generation(s)));
            lock(&self.acted).push((self.machine.clone(), entry.clone()));
            Ok(())
        }
    }

    /// **The owning machine's real acts, with one check before a stop: B8 — the
    /// full stop instruction is on the board a read-back accepted.**
    struct ChecksTheBoardFirst {
        sim: Arc<Sim>,
        inner: TheOwnersActs,
    }
    impl ActsOnAnInstruction for ChecksTheBoardFirst {
        fn act_once(&mut self, entry: &AnEntry) -> Result<(), String> {
            if entry.action == STOP_THIS_JOB {
                let board = self.sim.the_board_on_top().expect("a board is pinned");
                assert!(
                    board.instructions.iter().any(|e| e.operation == entry.operation && e.kind == AKindOfEntry::Action),
                    "B8: acted on before the board carried the full instruction"
                );
            }
            self.inner.act_once(entry)
        }
    }

    type Shared = Arc<Mutex<Box<dyn TheTelegramWorkersState>>>;

    struct AMember {
        name: String,
        listener: TheListener,
        router: TheRouter,
        store: Shared,
        jobs: Jobs,
        alive: bool,
        /// D2's first half, where this member owns jobs for real.
        acknowledgement: Option<TheListenersAcknowledgement>,
    }

    struct AFleet {
        sim: Arc<Sim>,
        clock: Arc<ItsClock>,
        members: Vec<AMember>,
        acted: Acted,
        latency: Option<Duration>,
    }

    fn the_machine(name: &str) -> String {
        format!("machine-{name}")
    }

    fn a_rendering_job(name: &str, generation: &str) -> AJobAsHeld {
        AJobAsHeld {
            job: format!("job-{name}"),
            label: format!("Job {}", name.to_uppercase()),
            generation: generation.into(),
            record_directory: true,
            rendering: Some(TheProgress { frame: 12, of: 40, percent: 30, finishing: false }),
            waiting: None,
        }
    }

    impl AFleet {
        fn new() -> AFleet {
            let clock = Arc::new(ItsClock(Mutex::new(Duration::ZERO)));
            let sim = Arc::new(Sim(Mutex::default(), clock.clone()));
            AFleet { sim, clock, members: Vec::new(), acted: Arc::default(), latency: None }
        }

        fn start(&mut self, name: &str) {
            self.start_with(name, None);
        }

        /// A member whose acts are [`TheOwnersActs`] over `owner`, where given.
        fn start_with(&mut self, name: &str, owner: Option<AStandInSupervisor>) {
            let index = self.members.len() + 1;
            let latency = self.latency.map(|took| (self.clock.clone(), took));
            let client = TheClient::over(Arc::new(ACaller { name: name.into(), sim: self.sim.clone(), latency }));
            let queue = Arc::new(TheSendQueue::new(client.clone(), Arc::new(NoWaits)));
            let store: Shared = Arc::new(Mutex::new(Box::new(InMemory::with_routing_key(&format!("{index:032x}")))));
            let jobs = Jobs::default();
            let me = WhoThisMachineIs { machine: the_machine(name), display: format!("Server {}", name.to_uppercase()).into() };
            let router = TheRouter::new(WhatTheRouterIsHanded {
                conversation: CHAT,
                me: me.clone(),
                store: Box::new(store.clone()),
                holds: Box::new(jobs.clone()),
                queue: queue.clone(),
                clock: self.clock.clone(),
                notes: Box::new(|_| {}),
            });
            let (actor, acknowledgement): (Box<dyn ActsOnAnInstruction>, _) = match owner {
                None => (Box::new(RecordsActs { machine: name.into(), recorded: HashSet::new(), acted: self.acted.clone(), jobs: jobs.clone() }), None),
                Some(supervisor) => (
                    Box::new(ChecksTheBoardFirst {
                        sim: self.sim.clone(),
                        inner: TheOwnersActs {
                            conversation: CHAT,
                            supervisor: Box::new(supervisor.with_context_store(store.clone())),
                            words: Box::new(supervisor.clone()),
                            holds: Box::new(jobs.clone()),
                            queue: queue.clone(),
                            notes: Box::new(|_| {}),
                        },
                    }),
                    Some(TheListenersAcknowledgement { conversation: CHAT, queue: queue.clone(), said: HashSet::new() }),
                ),
            };
            let listener = TheListener::new(WhatTheListenerIsHanded {
                client,
                queue,
                clock: self.clock.clone(),
                me,
                settings: TheSettings::for_the_conversation(CHAT),
                store: Box::new(store.clone()),
                actor,
                hands_on: Box::new(router.hands()),
                notes: Box::new(|_| {}),
            });
            self.members.push(AMember { name: name.into(), listener, router, store, jobs, alive: true, acknowledgement });
        }

        fn member(&mut self, name: &str) -> &mut AMember {
            self.members.iter_mut().find(|m| m.name == name).unwrap()
        }

        fn a_round(&mut self) {
            for member in self.members.iter_mut().filter(|m| m.alive) {
                member.router.before_each_turn(&mut member.listener);
                if let Some(acknowledgement) = member.acknowledgement.as_mut() {
                    acknowledgement.before_each_turn(&member.listener);
                }
                member.listener.a_turn();
                if let Some(ask) = member.listener.the_ask_to_make() {
                    let got = member.listener.client().get_updates(ask.offset, ask.wait_seconds);
                    member.listener.what_the_ask_brought(ask, got);
                }
                // R16: nothing this member was handed is left unanswered.
                self.sim.state().nothing_is_owed_by(&member.name);
            }
            *lock(&self.clock.0) += THE_READ_CADENCE;
        }

        fn rounds_until(&mut self, most: usize, done: impl Fn(&AFleet) -> bool) -> Option<usize> {
            for round in 0..most {
                if done(self) {
                    return Some(round);
                }
                self.a_round();
            }
            done(self).then_some(most)
        }

        fn holder(&self) -> Option<String> {
            let holding: Vec<&AMember> = self.members.iter().filter(|m| m.alive && m.listener.is_holding()).collect();
            (holding.len() == 1).then(|| holding[0].name.clone())
        }

        fn settled(names: &[&str]) -> (AFleet, String) {
            AFleet::settled_with(names, None)
        }

        fn settled_with(names: &[&str], latency: Option<Duration>) -> (AFleet, String) {
            AFleet::settled_with_blind_reads(names, latency, 0, false)
        }

        /// Settled on a stand-in where every read for `blind` reads after an
        /// unpin reports nothing pinned — the second live watch's likeliest
        /// cause of its bursts, from before the first machine starts; and where
        /// `reads_drop_the_marking` is set, one whose reads hand back no
        /// spoiler (B25).
        fn settled_with_blind_reads(
            names: &[&str],
            latency: Option<Duration>,
            blind: usize,
            reads_drop_the_marking: bool,
        ) -> (AFleet, String) {
            let mut fleet = AFleet::new();
            fleet.sim.state().blind_reads_after_an_unpin = blind;
            fleet.sim.state().reads_drop_the_marking = reads_drop_the_marking;
            fleet.latency = latency;
            for name in names {
                fleet.start(name);
            }
            // **Since 2026-10-18 the machines that do not hold announce only
            // once they have seen the holder's first renewal** (B14), about
            // fifty seconds after it claims: the bound was 80 rounds.
            fleet
                .rounds_until(120, |f| f.holder().is_some() && f.sim.the_board_on_top().is_some_and(|b| b.roster.len() == f.members.len()))
                .expect("one machine holds and every machine is on the roster");
            let holder = fleet.holder().unwrap();
            (fleet, holder)
        }

        fn said(&self, text: &str) -> usize {
            self.sim.said_to_the_user().iter().filter(|(_, t)| t.as_str() == text).count()
        }
    }

    /// **The first of the milestone's three at the desk: *how is it going* is
    /// one message from three machines, and the one killed first is named as
    /// not answering** (`Telegram` R10, R12, B12). **R11**: nothing is gathered
    /// before anyone asks. **F3**: the request is confirmed only after its
    /// entries are on the board.
    #[test]
    fn how_is_it_going_is_one_message_naming_the_machine_that_did_not_answer() {
        how_is_it_going_with(None);
    }

    /// **The same, with every call taking a third of a second on the machines'
    /// clock**, the order of a real line. Written after the first live run,
    /// where only the holder's own reply arrived within R12's ten seconds.
    #[test]
    fn how_is_it_going_with_a_real_lines_latency() {
        how_is_it_going_with(Some(Duration::from_millis(300)));
    }

    fn how_is_it_going_with(latency: Option<Duration>) {
        let (mut fleet, holder) = AFleet::settled_with(&["a", "b", "c", "d"], latency);
        for name in ["a", "b", "c"].into_iter().filter(|n| *n != holder) {
            *lock(&fleet.member(name).jobs.0) = vec![a_rendering_job(name, "1")];
        }
        fleet.member("d").alive = false;
        for _ in 0..20 {
            fleet.a_round();
        }
        assert!(fleet.sim.said_to_the_user().is_empty(), "R11: nothing is said before anyone asks");

        let asked = fleet.sim.the_user_types(CHAT, "Status?");
        fleet.a_round();
        assert!(fleet.sim.state().confirmed_below <= asked, "F3: not confirmed before its entries are on the board");
        fleet
            .rounds_until(30, |f| f.sim.said_to_the_user().iter().any(|(_, t)| t.contains("Did not answer.")))
            .expect("one message came back");
        for _ in 0..10 {
            fleet.a_round();
        }
        let said = fleet.sim.said_to_the_user();
        assert_eq!(said.len(), 1, "one message: {said:?}");
        let lines: Vec<&str> = said[0].1.lines().collect();
        assert_eq!(lines.len(), 8);
        assert!(said[0].1.contains("Server D\nDid not answer."));
        assert!(said[0].1.contains(&format!("Server {}\nIdle.", holder.to_uppercase())));
        for name in ["a", "b", "c"].into_iter().filter(|n| *n != holder) {
            let upper = name.to_uppercase();
            assert!(said[0].1.contains(&format!("Server {upper}\nJob {upper} · frame 12 of 40 · 30%")), "{lines:?}");
        }
        assert!(fleet.sim.state().confirmed_below > asked, "confirmed once its work was done");
        assert!(fleet.sim.the_board_on_top().unwrap().instructions.is_empty(), "B12: the state-requests left at their deadline");
    }

    /// **The second and third: a tap on a button resolves across the board to
    /// the machine standing as the job's owner, and a tap whose issuing machine
    /// is gone is answered with *nothing was done*** (`Telegram` R1, R2, R4,
    /// R13, R14, B15). The records exist before the buttons do.
    #[test]
    fn a_tap_reaches_its_owner_and_a_tap_on_a_gone_issuer_says_nothing_was_done() {
        let (mut fleet, holder) = AFleet::settled(&["a", "b", "c"]);
        let others: Vec<String> = ["a", "b", "c"].into_iter().filter(|n| *n != holder).map(str::to_string).collect();
        for name in &others {
            *lock(&fleet.member(name).jobs.0) = vec![a_rendering_job(name, "1")];
        }
        fleet.sim.the_user_types(CHAT, "Frame 120");
        fleet
            .rounds_until(30, |f| f.sim.state().buttons.values().any(|b| b["inline_keyboard"].as_array().is_some_and(|r| r.len() == 2)))
            .expect("the choice of job was offered");
        let (question, buttons) = {
            let s = fleet.sim.state();
            let (id, markup) = s.buttons.iter().next().map(|(id, m)| (*id, m.clone())).unwrap();
            assert_eq!(s.texts[&id], WHICH_JOB);
            // Sent without buttons, the records written, and only then the buttons.
            let sent = s.heard.iter().position(|(_, m, f)| m == "sendMessage" && f["text"] == json!(WHICH_JOB)).unwrap();
            assert!(s.heard[sent].2.get("reply_markup").is_none());
            (id, markup["inline_keyboard"].as_array().unwrap().clone())
        };
        let records: Vec<AnActionContextRecord> = fleet
            .member(&holder)
            .store
            .the_action_contexts_bound_to(question)
            .unwrap();
        assert_eq!(records.len(), 4);
        assert_eq!(
            records
                .iter()
                .filter(|record| record.action == crate::job_messages::ASK_TO_STOP_THIS_JOB)
                .count(),
            2
        );
        let data: Vec<String> = buttons
            .iter()
            .map(|row| row[0]["callback_data"].as_str().unwrap().to_string())
            .collect();
        assert!(data.iter().all(|d| d.len() == 44));
        let first_owner = records.iter().find(|r| r.token == data[0]).unwrap().owning_machine.clone();
        let second_owner = records.iter().find(|r| r.token == data[1]).unwrap().owning_machine.clone();
        assert_ne!(first_owner, second_owner);

        fleet.sim.the_user_taps(CHAT, question, &data[0]);
        fleet
            .rounds_until(30, |f| !lock(&f.acted).is_empty() && f.sim.the_board_on_top().is_some_and(|b| b.instructions.is_empty()))
            .expect("the owner acted and the holder trimmed it");
        {
            let acted = lock(&fleet.acted);
            assert_eq!(acted.len(), 1);
            assert_eq!(the_machine(&acted[0].0), first_owner, "resolved to the owner, not the holder");
            assert_eq!(acted[0].1.action, SENDING_A_FRAME);
            assert_eq!(acted[0].1.payload["frame"], json!(120));
        }

        // The issuing machine is gone for good; the other button now has nobody
        // to resolve it.
        fleet.member(&holder).alive = false;
        fleet.sim.the_user_taps(CHAT, question, &data[1]);
        fleet.rounds_until(90, |f| f.said(A_BUTTON_THAT_EXPIRED) == 1).expect("the press was answered");
        for _ in 0..15 {
            fleet.a_round();
        }
        assert_eq!(fleet.said(A_BUTTON_THAT_EXPIRED), 1, "answered once");
        assert_eq!(lock(&fleet.acted).len(), 1, "nothing was done");
        assert!(the_machine(&holder) != second_owner);
    }

    /// **The eighteenth notes, note 16 (`Telegram` C1b as narrowed
    /// 2026-10-24): *Which job?* offers Stop only beside a job still live.**
    /// A job that has ended is still a frame's candidate (R13) and keeps its
    /// own button, with no Stop beside it and no Stop record written. Before
    /// 2026-10-25 every candidate had *Stop …* beside it.
    #[test]
    fn eighteenth_6_which_job_offers_stop_only_beside_a_live_job() {
        let (mut fleet, holder) = AFleet::settled(&["a", "b", "c"]);
        let others: Vec<String> = ["a", "b", "c"].into_iter().filter(|n| *n != holder).map(str::to_string).collect();
        *lock(&fleet.member(&others[0]).jobs.0) = vec![a_rendering_job(&others[0], "1")];
        *lock(&fleet.member(&others[1]).jobs.0) =
            vec![AJobAsHeld { rendering: None, waiting: None, ..a_rendering_job(&others[1], "1") }];
        fleet.sim.the_user_types(CHAT, "Frame 120");
        fleet
            .rounds_until(30, |f| f.sim.state().buttons.values().any(|b| b["inline_keyboard"].as_array().is_some_and(|r| r.len() == 2)))
            .expect("the choice of job was offered");
        let (question, rows) = {
            let s = fleet.sim.state();
            let (id, markup) = s.buttons.iter().next().map(|(id, m)| (*id, m.clone())).unwrap();
            assert_eq!(s.texts[&id], WHICH_JOB);
            (id, markup["inline_keyboard"].as_array().unwrap().clone())
        };
        let labels = |row: &Value| -> Vec<String> {
            row.as_array().unwrap().iter().map(|b| b["text"].as_str().unwrap().to_string()).collect()
        };
        let live = format!("Job {}", others[0].to_uppercase());
        let ended = format!("Job {}", others[1].to_uppercase());
        // **The two jobs are on two servers, so each choice names its server
        // after the job** (R13 as changed 2026-11-11, the UI at every size,
        // T-01); the Stop beside it keeps the job's name alone.
        let server = |name: &str| format!("Server {}", name.to_uppercase());
        let rows: Vec<Vec<String>> = rows.iter().map(labels).collect();
        assert!(rows.contains(&vec![format!("{live} — {}", server(&others[0])), format!("Stop {live}")]), "{rows:?}");
        assert!(rows.contains(&vec![format!("{ended} — {}", server(&others[1]))]), "the ended job has no Stop: {rows:?}");
        let records = fleet.member(&holder).store.the_action_contexts_bound_to(question).unwrap();
        assert_eq!(
            records.iter().filter(|record| record.action == crate::job_messages::ASK_TO_STOP_THIS_JOB).count(),
            1,
            "one Stop record, for the live job alone"
        );
    }

    /// **`Telegram` R3: a button that cannot be read and a message that is
    /// neither request are answered at once, and nothing is boarded.**
    #[test]
    fn what_cannot_be_resolved_is_answered_and_not_boarded() {
        let (mut fleet, _) = AFleet::settled(&["a"]);
        let message = fleet.sim.a_message_from_the_bot("an old message");
        fleet.sim.the_user_taps(CHAT, message, "not a token of ours");
        fleet.sim.the_user_types(CHAT, "hello");
        fleet.rounds_until(10, |f| f.said(A_BUTTON_THAT_EXPIRED) == 1 && f.said(NOT_A_REQUEST) == 1).expect("both answered");
        for _ in 0..10 {
            fleet.a_round();
        }
        assert_eq!(fleet.said(A_BUTTON_THAT_EXPIRED) + fleet.said(NOT_A_REQUEST), 2, "each answered once");
        let s = fleet.sim.state();
        assert!(s.heard.iter().all(|(_, m, f)| m != "editMessageText" || !f["text"].as_str().unwrap().contains("tap-")));
    }

    /// The rented pass only pressed Start. Pairing and service updates are
    /// not typed requests, and must not produce the unknown-request reply.
    #[test]
    fn rented_pass_start_and_service_updates_get_no_command_reply() {
        let (mut fleet, _) = AFleet::settled(&["a"]);
        for text in ["/start", "/start setup", "/start@example_bot", "/start@example_bot setup"] {
            fleet.sim.the_user_types(CHAT, text);
        }
        fleet.sim.an_update(json!({ "message": { "message_id": 90_010,
            "chat": { "id": CHAT }, "from": { "is_bot": true }, "text": "status" } }));
        fleet.sim.an_update(json!({ "message": { "message_id": 90_011,
            "chat": { "id": CHAT }, "from": { "is_bot": true }, "text": "coordination" } }));
        fleet.sim.an_update(json!({ "message": { "message_id": 90_012,
            "chat": { "id": CHAT }, "pinned_message": { "message_id": 12, "text": "a pin" } } }));
        for _ in 0..12 { fleet.a_round(); }
        // **R15 as changed 2026-11-13 (problem 6): each `/start` is answered
        // with the setup's own words**, and nothing else is said.
        let said: Vec<String> = fleet.sim.said_to_the_user().into_iter().map(|(_, t)| t).collect();
        assert_eq!(said, vec![crate::walkthrough::HELLO_BACK.to_string(); 4], "{said:?}");
        assert!(fleet.sim.state().confirmed_below > 0, "ignored updates are confirmed");
        fleet.sim.the_user_types(CHAT, "hello");
        for _ in 0..8 { fleet.a_round(); }
        assert_eq!(fleet.said(NOT_A_REQUEST), 1, "unknown human text still gets help");
    }

    /// **`Telegram` P2, watched against the stand-in: an update from any other
    /// conversation is ignored** — not answered, not routed, and confirmed.
    #[test]
    fn nothing_from_another_conversation_is_answered_or_routed() {
        let (mut fleet, _) = AFleet::settled(&["a", "b"]);
        let message = fleet.sim.a_message_from_the_bot("a message");
        fleet.sim.the_user_types(999, "status");
        fleet.sim.the_user_types(999, "hello");
        let last = fleet.sim.the_user_taps(999, message, "not a token of ours");
        for _ in 0..20 {
            fleet.a_round();
        }
        assert!(fleet.sim.said_to_the_user().iter().all(|(id, _)| *id == message), "nothing was said");
        assert!(fleet.sim.state().confirmed_below > last, "and each was confirmed as dismissed");
        assert!(fleet.sim.the_board_on_top().unwrap().instructions.is_empty());
    }

    /// **`Telegram` R1a: a reply resolves by the replied-to message on the
    /// machine holding its record, and to the typed request; a reply to a
    /// message nobody holds a record for falls back, at its deadline, to the
    /// typed request's own handling — here R13's one candidate, routed
    /// directly.** And with no job at all, the user is told.
    #[test]
    fn a_reply_resolves_by_its_message_and_falls_back_when_nobody_can() {
        let (mut fleet, holder) = AFleet::settled(&["a", "b"]);
        let owner = if holder == "a" { "b" } else { "a" };
        *lock(&fleet.member(owner).jobs.0) = vec![a_rendering_job(owner, "1")];
        let picture = fleet.sim.a_message_from_the_bot("a frame of job");
        let key = fleet.member(owner).store.the_routing_key().unwrap();
        let mut record = AnActionContextRecord::issued_under(&key, CHAT, &the_machine(owner), Some(&format!("job-{owner}")), None, "stop", json!({}), "1").unwrap();
        record.source_message = Some(picture);
        fleet.member(owner).store.record_an_action_context(record).unwrap();

        fleet.sim.the_user_replies(picture, "Frame 5");
        fleet.rounds_until(30, |f| lock(&f.acted).len() == 1).expect("the reply reached the owner");
        assert_eq!(lock(&fleet.acted)[0].1.payload["frame"], json!(5));
        assert_eq!(lock(&fleet.acted)[0].1.action, SENDING_A_FRAME, "the typed request, never the record's stored action");

        let unrelated = fleet.sim.a_message_from_the_bot("a message with no record");
        fleet.sim.the_user_replies(unrelated, "Frame 6");
        fleet.rounds_until(40, |f| lock(&f.acted).len() == 2).expect("the fallback routed the one candidate directly");
        assert_eq!(lock(&fleet.acted)[1].1.payload["frame"], json!(6));
        assert_eq!(the_machine(&lock(&fleet.acted)[1].0), the_machine(owner));

        lock(&fleet.member(owner).jobs.0).clear();
        fleet.sim.the_user_types(CHAT, "Frame 7");
        fleet.rounds_until(30, |f| f.said(NO_JOB_TO_SEND_A_FRAME_FROM) == 1).expect("told there is no job");
    }

    /// The pin calls one machine made.
    fn pins_by(fleet: &AFleet, name: &str) -> usize {
        fleet.sim.state().heard.iter().filter(|(n, m, _)| n == name && m == "pinChatMessage").count()
    }

    /// **The fourteenth notes, note 2, D1's other half: a lone server under a
    /// dead server's board answers *how is it going* with its own job**,
    /// having pinned once — its own board, which lists it (B3: the claimant
    /// lists itself; R10: the holder's own reply is never pinned). The dead
    /// board's roster is empty, as the polite stop leaves it.
    #[test]
    fn a_lone_server_under_a_dead_board_pins_once_and_answers_with_its_own_job() {
        let mut fleet = AFleet::new();
        let mut dead = crate::board::text::tests::a_board("machine-gone");
        dead.roster.clear();
        let id = fleet.sim.a_message_from_the_bot(&dead.compose().unwrap());
        fleet.sim.state().pins.push(id);
        fleet.start("a");
        *lock(&fleet.member("a").jobs.0) = vec![a_rendering_job("a", "1")];
        fleet.rounds_until(60, |f| f.holder().as_deref() == Some("a")).expect("it takes the slot");
        fleet.sim.the_user_types(CHAT, "status");
        fleet.rounds_until(30, |f| !f.sim.said_to_the_user().is_empty()).expect("answered");
        for _ in 0..90 {
            fleet.a_round();
        }
        let said = fleet.sim.said_to_the_user();
        assert_eq!(said.len(), 1, "{said:?}");
        assert_eq!(said[0].1, "Server A\nJob A · frame 12 of 40 · 30%");
        assert_eq!(pins_by(&fleet, "a"), 1, "one pin, its own board's");
    }

    /// **The fourteenth notes, note 2, D6's routing half (B14's stated cost):
    /// until a newcomer's announcement is admitted, a gather leaves it out and
    /// so does a plain *send a frame*'s choice of jobs, while a tap on one of
    /// its own messages reaches it and is acted on. Fresh requests after
    /// admission include it.** It starts just after the holder renewed, so its
    /// wait is the whole interval.
    #[test]
    fn a_newcomer_is_left_out_of_gathers_until_listed_and_a_tap_reaches_it_before() {
        let (mut fleet, holder) = AFleet::settled(&["a"]);
        let board_id = fleet.member(&holder).store.the_board().unwrap().unwrap();
        let heartbeat = |f: &AFleet| {
            let s = f.sim.state();
            match what_is_pinned(&json!({ "pinned_message": s.the_pinned_message(board_id) })) {
                WhatIsPinned::ABoard { board, .. } => board.heartbeat,
                _ => unreachable!("the holder's board reads"),
            }
        };
        let before = heartbeat(&fleet);
        fleet.rounds_until(40, |f| heartbeat(f) != before).expect("the holder renewed");
        fleet.start("b");
        *lock(&fleet.member("b").jobs.0) = vec![a_rendering_job("b", "1")];
        let listed = |f: &AFleet| f.sim.the_board_on_top().is_some_and(|b| b.roster.iter().any(|r| r.machine == the_machine("b")));

        // A tap on one of its messages, before it announces.
        let picture = fleet.sim.a_message_from_the_bot("a frame of job b");
        let key = fleet.member("b").store.the_routing_key().unwrap();
        let mut record =
            AnActionContextRecord::issued_under(&key, CHAT, &the_machine("b"), Some("job-b"), None, "stop", json!({}), "1").unwrap();
        record.source_message = Some(picture);
        let token = record.token.clone();
        fleet.member("b").store.record_an_action_context(record).unwrap();
        fleet.sim.the_user_taps(CHAT, picture, &token);
        fleet.rounds_until(15, |f| lock(&f.acted).len() == 1).expect("the tap reached it");
        assert_eq!(lock(&fleet.acted)[0].0, "b");
        assert!(!listed(&fleet), "and it has not announced");

        // A gather and a plain *send a frame* in the same window leave it out.
        fleet.sim.the_user_types(CHAT, "status");
        fleet.rounds_until(10, |f| f.said("Server A\nIdle.") == 1).expect("the gather was answered");
        fleet.sim.the_user_types(CHAT, "Frame 7");
        fleet.rounds_until(10, |f| f.said(NO_JOB_TO_SEND_A_FRAME_FROM) == 1).expect("no job to choose");
        assert!(!listed(&fleet), "still not listed: {:?}", fleet.sim.said_to_the_user());
        assert_eq!(lock(&fleet.acted).len(), 1);

        // Once listed, fresh requests include it.
        fleet.rounds_until(40, listed).expect("listed after the renewal it saw");
        fleet.sim.the_user_types(CHAT, "status");
        fleet
            .rounds_until(10, |f| f.sim.said_to_the_user().iter().any(|(_, t)| t.contains("Server B\nJob B")))
            .expect("the gather names it");
        fleet.sim.the_user_types(CHAT, "Frame 7");
        fleet.rounds_until(15, |f| lock(&f.acted).len() == 2).expect("frame reached it");
        let acted = lock(&fleet.acted);
        assert_eq!(acted[1].0, "b");
        assert_eq!(acted[1].1.action, SENDING_A_FRAME);
    }

    /// Pin calls accepted, and pinned-message lines written, so far.
    fn the_pins(fleet: &AFleet) -> (usize, usize) {
        let s = fleet.sim.state();
        (s.heard.iter().filter(|(_, m, _)| m == "pinChatMessage").count(), s.lines)
    }

    /// **The live watch's own sequence, with its pins counted** — four
    /// servers start and settle, one that is not holding is killed, *status*,
    /// *frame 1* and a tap, then the holder killed and a tap on the
    /// other button. Written after the first live run, where only the holder's
    /// reply reached the gather and 98 pin calls were made against the plan's
    /// worked pricing of about fifteen to twenty (`Telegram` B20).
    #[test]
    fn the_live_watchs_sequence_and_what_its_pins_cost() {
        the_live_watchs_sequence_with_blind_reads(0, false);
    }

    /// **`Telegram` B25: no reader relies on the spoiler.** The live watch's
    /// sequence on a conversation whose pin updates and `getChat` hand back no
    /// entity list says the same to the user and costs the same pins as one
    /// whose reads carry it.
    #[test]
    fn the_live_watchs_sequence_is_the_same_when_reads_hand_back_no_spoiler() {
        let kept = the_live_watchs_sequence_with_blind_reads(0, false);
        let dropped = the_live_watchs_sequence_with_blind_reads(0, true);
        assert_eq!(kept, dropped);
    }

    /// **The same sequence, on a stand-in where the six reads after every unpin
    /// report nothing pinned** — the likeliest cause of the second live watch's
    /// 33 extra pins of the holder's own board, in bursts of six (2026-09-14).
    /// The cap is the same, and so is the rule that every pin call writes a
    /// line: a holder that pinned its still-pinned board on such a read fails
    /// both.
    #[test]
    fn the_live_watchs_sequence_costs_the_same_when_reads_lag_after_an_unpin() {
        the_live_watchs_sequence_with_blind_reads(6, false);
    }

    /// Runs the sequence and gives back the pins it cost at the end and every
    /// message said to the user, in order.
    fn the_live_watchs_sequence_with_blind_reads(blind: usize, reads_drop_the_marking: bool) -> ((usize, usize), Vec<String>) {
        let (mut fleet, holder) = AFleet::settled_with_blind_reads(&["a", "b", "c", "d"], None, blind, reads_drop_the_marking);
        // A few reads for the last re-announcements to a new holder (B14).
        for _ in 0..10 {
            fleet.a_round();
        }
        let at_rest = the_pins(&fleet);
        let settled = at_rest;
        // The Creator's own minutes before they type: B20's *at rest, zero new
        // lines*, which a re-pin cadence would break.
        for _ in 0..150 {
            fleet.a_round();
        }
        assert_eq!(the_pins(&fleet), at_rest, "five minutes at rest pinned nothing");
        let killed = ["d", "c", "b", "a"].into_iter().find(|n| *n != holder).unwrap().to_string();
        fleet.member(&killed).alive = false;
        let owners: Vec<String> =
            ["a", "b", "c", "d"].into_iter().filter(|n| *n != holder && *n != killed).map(str::to_string).collect();
        for name in &owners {
            *lock(&fleet.member(name).jobs.0) = vec![a_rendering_job(name, "1")];
        }

        // 1. status
        fleet.sim.the_user_types(CHAT, "status");
        fleet
            .rounds_until(30, |f| f.sim.said_to_the_user().iter().any(|(_, t)| t.contains("Did not answer.")))
            .expect("one message came back");
        for _ in 0..10 {
            fleet.a_round();
        }
        let said = fleet.sim.said_to_the_user();
        assert_eq!(said.len(), 1, "one message: {said:?}");
        let lines: Vec<&str> = said[0].1.lines().collect();
        assert_eq!(lines.len(), 8, "{lines:?}");
        assert!(said[0].1.contains(&format!("Server {}\nDid not answer.", killed.to_uppercase())), "{lines:?}");
        assert!(said[0].1.contains(&format!("Server {}\nIdle.", holder.to_uppercase())), "{lines:?}");
        for name in &owners {
            let upper = name.to_uppercase();
            assert!(said[0].1.contains(&format!("Server {upper}\nJob {upper} · frame 12 of 40 · 30%")), "every live server answered: {lines:?}");
        }
        let step_one = the_pins(&fleet);

        // 2. frame 1, and a tap resolved to its owner
        fleet.sim.the_user_types(CHAT, "Frame 1");
        fleet
            .rounds_until(30, |f| f.sim.state().buttons.values().any(|b| b["inline_keyboard"].as_array().is_some_and(|r| r.len() == 2)))
            .expect("the choice of job was offered");
        let (question, data) = {
            let s = fleet.sim.state();
            let (id, markup) = s.buttons.iter().next().map(|(id, m)| (*id, m.clone())).unwrap();
            let data: Vec<String> = markup["inline_keyboard"].as_array().unwrap().iter().map(|row| row[0]["callback_data"].as_str().unwrap().to_string()).collect();
            (id, data)
        };
        fleet.sim.the_user_taps(CHAT, question, &data[0]);
        fleet
            .rounds_until(30, |f| !lock(&f.acted).is_empty() && f.sim.the_board_on_top().is_some_and(|b| b.instructions.is_empty()))
            .expect("the owner acted and the holder trimmed it");
        let step_two = the_pins(&fleet);

        // 3. the issuer gone, and a tap on its other button
        fleet.member(&holder).alive = false;
        fleet.sim.the_user_taps(CHAT, question, &data[1]);
        fleet.rounds_until(120, |f| f.said(A_BUTTON_THAT_EXPIRED) == 1).expect("the press was answered");
        for _ in 0..15 {
            fleet.a_round();
        }
        assert_eq!(fleet.said(A_BUTTON_THAT_EXPIRED), 1, "answered once");
        assert_eq!(lock(&fleet.acted).len(), 1, "nothing was done for the second tap");
        let step_three = the_pins(&fleet);

        eprintln!(
            "pin calls and lines: settled {settled:?}; after status {step_one:?}; after the tap {step_two:?}; after the expired tap {step_three:?}"
        );
        // B20's worked pricing for this sequence is about fifteen to twenty
        // lines; the first live run made 98 pin calls.
        assert!(step_one.0 <= 20 && step_three.0 <= 20, "pin calls: {step_one:?} {step_three:?}");
        assert_eq!(step_three.0, step_three.1, "every pin call wrote a line: nothing was pinned while still pinned");
        // B25: the pin updates carried the spoiler exactly where the stand-in
        // was set to keep it.
        let carried = fleet.sim.state().updates.iter().filter(|u| u.pointer("/message/pinned_message/entities").is_some()).count();
        assert_eq!(carried > 0, !reads_drop_the_marking, "{carried} pin updates carried the spoiler");
        (step_three, fleet.sim.said_to_the_user().into_iter().map(|(_, text)| text).collect())
    }

    /// **F3, B2 and fix-here item 1 — a tap the full board cannot admit is
    /// answered truthfully and its update confirmed, and every later update is
    /// still heard.** Before, the routing kept the refused proposal pending for
    /// ever and the listener never moved past that update.
    #[test]
    fn a_tap_the_full_board_cannot_admit_is_refused_and_nothing_after_it_waits() {
        let (mut fleet, holder) = AFleet::settled(&["a"]);
        // One instruction to a machine that is gone fills the board to within a
        // hundred units of Telegram's bound.
        let board = fleet.sim.the_board_on_top().unwrap();
        let mut filler = crate::listener::an_action_for("gone", "filler", json!("")).unwrap();
        let mut fits = |size: usize| {
            filler.payload = json!("x".repeat(size));
            matches!(admit(&board, &filler, "t+99999"), AnAdmission::Accepted(_))
        };
        let mut size = 0;
        while fits(size + 100) {
            size += 100;
        }
        assert!(fits(size) && size > 0);
        let filler_operation = filler.operation.clone();
        fleet.member(&holder).listener.propose(filler);
        fleet
            .rounds_until(5, |f| f.sim.the_board_on_top().is_some_and(|b| b.instructions.iter().any(|e| e.operation == filler_operation)))
            .expect("the filler was admitted");

        let message = fleet.sim.a_message_from_the_bot("a job message");
        let key = fleet.member(&holder).store.the_routing_key().unwrap();
        let mut record =
            AnActionContextRecord::issued_under(&key, CHAT, &the_machine(&holder), Some("job-x"), None, STOP_THIS_JOB, json!({}), "1").unwrap();
        record.source_message = Some(message);
        let token = record.token.clone();
        fleet.member(&holder).store.record_an_action_context(record).unwrap();
        let tapped = fleet.sim.the_user_taps(CHAT, message, &token);
        fleet
            .rounds_until(10, |f| f.sim.said_to_the_user().iter().any(|(_, t)| t.contains("the pinned message is full")))
            .expect("the refusal was said");
        fleet.rounds_until(10, |f| f.sim.state().confirmed_below > tapped).expect("F3: the refused tap's update was confirmed");
        let typed = fleet.sim.the_user_types(CHAT, "hello");
        fleet.rounds_until(10, |f| f.said(NOT_A_REQUEST) == 1).expect("a later update is still heard");
        fleet.rounds_until(10, |f| f.sim.state().confirmed_below > typed).expect("and confirmed");
        assert!(fleet.sim.said_to_the_user().iter().all(|(_, t)| !t.contains("resolve a button press")), "Rule 9: no internal name");
    }

    /// **D2, B8 and fix-here item 3 — on one machine, which both listens and
    /// owns the job, a tapped stop is said sent, and is submitted only once a
    /// read-back has accepted the full instruction.** Before, the holder acted
    /// before writing, and *Stop sent* was never said.
    #[test]
    fn on_one_machine_a_tapped_stop_is_said_sent_and_submitted_only_once_the_board_holds_it() {
        let mut fleet = AFleet::new();
        let supervisor = AStandInSupervisor::default();
        fleet.start_with("a", Some(supervisor.clone()));
        fleet.rounds_until(60, |f| f.holder().is_some()).expect("it holds");
        *lock(&fleet.member("a").jobs.0) = vec![a_rendering_job("a", "1")];
        let message = fleet.sim.a_message_from_the_bot("a picture of a frame");
        let client = TheClient::over(Arc::new(ACaller { name: "a".into(), sim: fleet.sim.clone(), latency: None }));
        let mut messages = TheJobMessages {
            conversation: CHAT,
            store: Box::new(fleet.member("a").store.clone()),
            queue: Arc::new(TheSendQueue::new(client, Arc::new(NoWaits))),
            notes: Box::new(|_| {}),
        };
        let subject = TheSubject {
            owning_machine: the_machine("a"),
            job: Some("job-a".into()),
            hold: None,
            generation: "1".into(),
        };
        let button = messages
            .a_stop_button(message, &subject, "Server A", "Job A")
            .unwrap();
        fleet.sim.the_user_taps(CHAT, message, button["callback_data"].as_str().unwrap());
        fleet.rounds_until(20, |f| f.sim.state().texts.values().any(|text|text.starts_with("Server A\nJob A\nStop this job?"))).expect("the confirmation was sent");
        assert!(supervisor.heard().commands.is_empty(),"opening Stop is no command");
        assert_eq!(fleet.said("Server A\nJob A\nStop sent."),0);
        let question=*fleet.sim.state().texts.iter().find(|(_,text)|text.starts_with("Server A\nJob A\nStop this job?")).unwrap().0;
        let record=fleet.member("a").store.the_action_contexts_bound_to(question).unwrap().into_iter().find(|record|record.payload["confirmed"]==json!(true)).unwrap();
        fleet.sim.the_user_taps(CHAT,question,&record.token);
        fleet.rounds_until(20, |f| f.said("Server A\nJob A\nStop sent.") == 1).expect("D2's first half was said");
        fleet.rounds_until(20, |_| !supervisor.heard().commands.is_empty()).expect("the stop was submitted");
        fleet
            .rounds_until(20, |f| f.sim.the_board_on_top().is_some_and(|b| b.instructions.is_empty()))
            .expect("acknowledged and trimmed");
        for _ in 0..10 {
            fleet.a_round();
        }
        assert_eq!(fleet.said("Server A\nJob A\nStop sent."), 1, "said once");
        assert_eq!(supervisor.heard().commands.len(), 1, "submitted once");
    }

    /// **Five taps in two seconds** — one read cadence — on one button.
    fn five_taps(fleet: &AFleet, message: i64, data: &str) -> Vec<String> {
        (0..5)
            .map(|_| {
                let update = fleet.sim.the_user_taps(CHAT, message, data);
                let s = fleet.sim.state();
                let tap = s.updates.iter().find(|u| u["update_id"] == json!(update)).unwrap();
                tap["callback_query"]["id"].as_str().unwrap().to_string()
            })
            .collect()
    }

    /// The words each of these taps was answered with, in order.
    fn the_answers_to(fleet: &AFleet, taps: &[String]) -> Vec<String> {
        let s = fleet.sim.state();
        taps.iter().map(|t| s.answer_words.get(t).cloned().unwrap_or_default()).collect()
    }

    fn sent_then_already_sent() -> Vec<String> {
        let mut words = vec!["Sent.".to_string()];
        words.extend(std::iter::repeat_n("Already sent.".to_string(), 4));
        words
    }

    /// **Telegram when things aren't ideal, problem 2 — the Creator's own
    /// example: five impatient taps, on each kind of button** (`Telegram` R16
    /// and R4 as changed 2026-11-13, D2). Each tap is answered at once with
    /// words — *Sent.*, then *Already sent.* — and the four repeats make no
    /// instruction: one confirmation question, one *Stop sent.* and one stop
    /// submitted, no *Already answered.*; one frame sent; one stop question
    /// from *Which job?*; one answer to a button that cannot be read. Before,
    /// every tap was answered with no words and each was acted on.
    #[test]
    fn not_ideal_2_five_taps_in_two_seconds_on_each_kind_of_button_act_once() {
        // The job's own Stop, then its confirmation, on one machine that
        // both listens and owns the job.
        let mut fleet = AFleet::new();
        let supervisor = AStandInSupervisor::default();
        fleet.start_with("a", Some(supervisor.clone()));
        fleet.rounds_until(60, |f| f.holder().is_some()).expect("it holds");
        *lock(&fleet.member("a").jobs.0) = vec![a_rendering_job("a", "1")];
        let message = fleet.sim.a_message_from_the_bot("the job's message");
        let client = TheClient::over(Arc::new(ACaller { name: "a".into(), sim: fleet.sim.clone(), latency: None }));
        let mut messages = TheJobMessages {
            conversation: CHAT,
            store: Box::new(fleet.member("a").store.clone()),
            queue: Arc::new(TheSendQueue::new(client, Arc::new(NoWaits))),
            notes: Box::new(|_| {}),
        };
        let subject = TheSubject { owning_machine: the_machine("a"), job: Some("job-a".into()), hold: None, generation: "1".into() };
        let button = messages.a_stop_button(message, &subject, "Server A", "Job A").unwrap();
        let taps = five_taps(&fleet, message, button["callback_data"].as_str().unwrap());
        let asked = |f: &AFleet| f.sim.state().texts.values().filter(|t| t.starts_with("Server A\nJob A\nStop this job?")).count();
        fleet.rounds_until(20, |f| asked(f) == 1).expect("the confirmation was asked");
        for _ in 0..15 {
            fleet.a_round();
        }
        assert_eq!(the_answers_to(&fleet, &taps), sent_then_already_sent(), "the job's Stop");
        assert_eq!(asked(&fleet), 1, "one confirmation question");
        let question = *fleet.sim.state().texts.iter().find(|(_, t)| t.starts_with("Server A\nJob A\nStop this job?")).unwrap().0;
        let record = fleet
            .member("a")
            .store
            .the_action_contexts_bound_to(question)
            .unwrap()
            .into_iter()
            .find(|r| r.payload["confirmed"] == json!(true))
            .unwrap();
        let taps = five_taps(&fleet, question, &record.token);
        fleet.rounds_until(20, |f| f.said("Server A\nJob A\nStop sent.") >= 1).expect("the stop was said sent");
        for _ in 0..15 {
            fleet.a_round();
        }
        assert_eq!(the_answers_to(&fleet, &taps), sent_then_already_sent(), "the confirming Stop");
        assert_eq!(fleet.said("Server A\nJob A\nStop sent."), 1, "Stop sent. once");
        assert_eq!(fleet.said("Server A\nJob A\nAlready answered."), 0, "no repeat reached the owner");
        assert_eq!(supervisor.heard().commands.len(), 1, "one stop submitted");
        // Once the first tap has left hand, one more tap on the confirmation
        // reaches the owner: *Already answered.*, without a sound (the
        // stand-in's B24 check), and no second *Stop sent.* (D2).
        fleet.rounds_until(20, |f| f.sim.the_board_on_top().is_some_and(|b| b.instructions.is_empty())).expect("trimmed");
        fleet.sim.the_user_taps(CHAT, question, &record.token);
        fleet.rounds_until(20, |f| f.said("Server A\nJob A\nAlready answered.") == 1).expect("the late tap was answered");
        for _ in 0..10 {
            fleet.a_round();
        }
        assert_eq!(fleet.said("Server A\nJob A\nStop sent."), 1, "Stop sent. once for this stop");
        assert_eq!(supervisor.heard().commands.len(), 1, "still one stop submitted");
        // **The Creator's addition of 2026-11-13: nothing in between stays.**
        // The question became *Stop sent.*, with no buttons and no new
        // message; once the job's ending is told, it goes.
        {
            let s = fleet.sim.state();
            assert_eq!(s.texts[&question], "Server A\nJob A\nStop sent.", "the question became Stop sent.");
            assert!(s.buttons.get(&question).is_none_or(|b| b["inline_keyboard"].as_array().is_some_and(Vec::is_empty)));
            let sent_anew = s.heard.iter().filter(|(_, m, f)| m == "sendMessage" && f["text"] == json!("Server A\nJob A\nStop sent.")).count();
            assert_eq!(sent_anew, 0, "no new message says Stop sent.");
        }
        assert_eq!(messages.the_in_between_messages_go("job-a").unwrap(), 1, "the question goes once the ending is told");
        assert_eq!(messages.the_in_between_messages_go("job-a").unwrap(), 0, "and only once");
        assert_eq!(fleet.sim.state().deleted, vec![question]);
        assert_eq!(fleet.said("Server A\nJob A\nStop sent."), 0, "nothing in between stays");

        // *Which job?*: its frame button and its Stop, two jobs on one server.
        let (mut fleet, holder) = AFleet::settled(&["a"]);
        *lock(&fleet.member(&holder).jobs.0) = vec![a_rendering_job("a", "1"), a_rendering_job("b", "1")];
        fleet.sim.the_user_types(CHAT, "/frame 12");
        fleet
            .rounds_until(30, |f| f.sim.state().buttons.values().any(|b| b["inline_keyboard"].as_array().is_some_and(|r| r.len() == 2)))
            .expect("Which job? was asked");
        let (question, rows) = {
            let s = fleet.sim.state();
            let (id, markup) = s.buttons.iter().next().map(|(id, m)| (*id, m.clone())).unwrap();
            (id, markup["inline_keyboard"].as_array().unwrap().clone())
        };
        let frame_taps = five_taps(&fleet, question, rows[0][0]["callback_data"].as_str().unwrap());
        let stop_taps = five_taps(&fleet, question, rows[1][1]["callback_data"].as_str().unwrap());
        fleet.rounds_until(30, |f| lock(&f.acted).len() >= 2).expect("both acted on");
        for _ in 0..15 {
            fleet.a_round();
        }
        assert_eq!(the_answers_to(&fleet, &frame_taps), sent_then_already_sent(), "a frame button");
        assert_eq!(the_answers_to(&fleet, &stop_taps), sent_then_already_sent(), "Which job?'s Stop");
        {
            let acted = lock(&fleet.acted);
            assert_eq!(acted.iter().filter(|(_, e)| e.action == SENDING_A_FRAME).count(), 1, "one frame sent: {acted:?}");
            assert_eq!(
                acted.iter().filter(|(_, e)| e.action == crate::job_messages::ASK_TO_STOP_THIS_JOB).count(),
                1,
                "one stop question: {acted:?}"
            );
        }

        // A button that cannot be read.
        let old = fleet.sim.a_message_from_the_bot("an old message");
        let taps = five_taps(&fleet, old, "not a token of ours");
        fleet.rounds_until(10, |f| f.said(A_BUTTON_THAT_EXPIRED) == 1).expect("answered");
        for _ in 0..10 {
            fleet.a_round();
        }
        assert_eq!(the_answers_to(&fleet, &taps), sent_then_already_sent(), "a button that cannot be read");
        assert_eq!(fleet.said(A_BUTTON_THAT_EXPIRED), 1, "said once, not five times");
    }

    /// **B12, R10 and fix-here item 17 — a gather is answered as soon as every
    /// server asked has replied**, well before its ten-second deadline.
    #[test]
    fn a_gather_is_answered_as_soon_as_every_server_asked_has_replied() {
        let (mut fleet, holder) = AFleet::settled(&["a", "b", "c"]);
        for _ in 0..10 {
            fleet.a_round();
        }
        fleet.sim.the_user_types(CHAT, "status");
        // **The holder's own board, read whatever is pinned over it.** Until
        // 2026-10-18 this read the board on top, which shows the gather only
        // where every reply is pinned in a later round than the boarding —
        // so only where the holder takes its turn last. Since then the
        // machines that do not hold announce after the first renewal (B14),
        // the slot settles on the first machine to claim, and the replies
        // pinned over the board in the boarding's own round hid it.
        let board_id = fleet.member(&holder).store.the_board().unwrap().unwrap();
        let on_the_board = move |f: &AFleet| {
            let s = f.sim.state();
            matches!(
                what_is_pinned(&json!({ "pinned_message": s.the_pinned_message(board_id) })),
                WhatIsPinned::ABoard { board, .. } if board.instructions.iter().any(|e| e.kind == AKindOfEntry::StateRequest)
            )
        };
        fleet.rounds_until(10, on_the_board).expect("the gather was boarded");
        let boarded = *lock(&fleet.clock.0);
        fleet.rounds_until(30, |f| !f.sim.said_to_the_user().is_empty()).expect("answered");
        let answered_after = lock(&fleet.clock.0).saturating_sub(boarded);
        eprintln!("the gather was answered {answered_after:?} after it was boarded");
        assert!(
            answered_after < THE_DEFAULT_RESOLUTION_DEADLINE,
            "answered {answered_after:?} after boarding, which is not before R12's deadline"
        );
        for _ in 0..10 {
            fleet.a_round();
        }
        let said = fleet.sim.said_to_the_user();
        assert_eq!(said.len(), 1, "one message: {said:?}");
        assert!(!said[0].1.contains("Did not answer."), "{said:?}");
        assert!(fleet.sim.the_board_on_top().unwrap().instructions.is_empty());
    }

    /// **`Telegram` B9a — a stop one protocol version ahead, boarded for an
    /// older owner, is refused and acknowledged, with no act.** A newer machine
    /// proposes it through its own machinery message (B15), the holder admits
    /// it, and the owner reads it on the board. The owner submits nothing,
    /// records the refusal beside the identity, tells the user its Smoozy is
    /// older, and acknowledges it, so the entry leaves the board and nobody is
    /// told it *has not confirmed*. Before piece 11 the owner submitted the
    /// stop and recorded it done.
    #[test]
    fn an_entry_one_version_ahead_is_refused_and_acknowledged_with_no_act() {
        use crate::board::instructions::{TheAddressee, THE_PROTOCOL_VERSION};
        use crate::board::text::TheUtterance;
        let mut fleet = AFleet::new();
        let supervisor = AStandInSupervisor::default();
        fleet.start("a");
        fleet.rounds_until(60, |f| f.holder().is_some()).expect("a holds");
        fleet.start_with("b", Some(supervisor.clone()));
        *lock(&fleet.member("b").jobs.0) = vec![a_rendering_job("b", "1")];
        fleet
            .rounds_until(60, |f| f.sim.the_board_on_top().is_some_and(|b| b.roster.len() == 2))
            .expect("both on the roster");

        let newer = AnEntry {
            version: THE_PROTOCOL_VERSION + 1,
            operation: "newer-stop".into(),
            addressee: TheAddressee::Machine(the_machine("b")),
            kind: AKindOfEntry::Action,
            subjects: vec!["job-b".into()],
            action: STOP_THIS_JOB.into(),
            payload: json!({ "generation": "1", "labels": { "server": "Server B", "label": "Job B", "button": "Stop this job" } }),
            source_update: None,
            accepted_at: String::new(),
            deadline_seconds: 30,
        };
        let proposal = TheUtterance { machine: "machine-newer".into(), display: "Server NEWER".into(), proposed: vec![newer], ..Default::default() };
        {
            let mut s = fleet.sim.state();
            s.next_message += 1;
            let id = s.next_message;
            s.texts.insert(id, proposal.compose().unwrap());
            let pinned = s.the_pinned_message(id);
            s.pins.push(id);
            s.next_update += 1;
            let update = s.next_update;
            s.updates.push(json!({ "update_id": update, "message": { "message_id": 50_000 + update, "chat": { "id": CHAT }, "pinned_message": pinned } }));
        }
        fleet
            .rounds_until(30, |f| {
                f.sim.the_board_on_top().is_some_and(|b| b.instructions.iter().any(|e| e.operation == "newer-stop"))
                    || !supervisor.heard().recorded.is_empty()
            })
            .expect("the holder admits the newer machine's proposal");
        fleet
            .rounds_until(60, |f| f.sim.the_board_on_top().is_some_and(|b| b.instructions.is_empty()))
            .expect("the entry leaves the board");
        for _ in 0..30 {
            fleet.a_round();
        }
        let said = fleet.sim.said_to_the_user();
        assert!(supervisor.heard().commands.is_empty(), "B9a: an entry of a version the owner does not speak is never acted on");
        assert!(said.iter().all(|(_, t)| !t.contains("did not confirm")), "B9a: never *did not confirm*");
        assert_eq!(
            said.iter().filter(|(_, t)| t.as_str() == "Server B\nJob B\n\u{201c}Stop this job\u{201d} failed: update Smoozy on this server.").count(),
            1,
            "B9a: the user is told once that the server's Smoozy is older: {said:?}"
        );
        assert_eq!(
            supervisor.heard().recorded.get("newer-stop"),
            Some(&crate::actions::ARecordedOutcome::Failed(crate::board::instructions::WHY_AN_ENTRY_OF_ANOTHER_VERSION_IS_REFUSED.into())),
            "B9: the refusal is recorded beside the identity"
        );
    }

    /// **`Telegram` B9a — a newer listener's context-resolution entry for a tap
    /// on an older machine's button is not resolved there**, so nothing is
    /// submitted and the entry ends at its own deadline. Before piece 11 the
    /// older issuer resolved it by its own rules and the stop was submitted.
    #[test]
    fn a_newer_resolution_entry_is_not_resolved_by_an_older_issuer() {
        use crate::board::instructions::THE_PROTOCOL_VERSION;
        use crate::board::text::TheUtterance;
        use crate::routing::context::{a_taps_resolution, ATapsEvidence};
        use crate::routing::token::WhatATokenNames;
        let mut fleet = AFleet::new();
        let supervisor = AStandInSupervisor::default();
        fleet.start("a");
        fleet.rounds_until(60, |f| f.holder().is_some()).expect("a holds");
        fleet.start_with("b", Some(supervisor.clone()));
        *lock(&fleet.member("b").jobs.0) = vec![a_rendering_job("b", "1")];
        fleet
            .rounds_until(60, |f| f.sim.the_board_on_top().is_some_and(|b| b.roster.len() == 2))
            .expect("both on the roster");
        let message = fleet.sim.a_message_from_the_bot("a picture of a frame");
        let client = TheClient::over(Arc::new(ACaller { name: "b".into(), sim: fleet.sim.clone(), latency: None }));
        let mut messages = TheJobMessages {
            conversation: CHAT,
            store: Box::new(fleet.member("b").store.clone()),
            queue: Arc::new(TheSendQueue::new(client, Arc::new(NoWaits))),
            notes: Box::new(|_| {}),
        };
        let subject = TheSubject { owning_machine: the_machine("b"), job: Some("job-b".into()), hold: None, generation: "1".into() };
        let button = messages.a_stop_button(message, &subject, "Server B", "Job B").unwrap();
        let token = button["callback_data"].as_str().unwrap().to_string();
        let evidence = ATapsEvidence { token: token.clone(), callback: "cb-newer".into(), conversation: CHAT, source_message: message, label: None, pressed_at: None };
        let mut newer = a_taps_resolution(&evidence, 1, &WhatATokenNames::read(&token).unwrap());
        newer.version = THE_PROTOCOL_VERSION + 1;
        let proposal = TheUtterance { machine: "machine-newer".into(), display: "Server NEWER".into(), proposed: vec![newer], ..Default::default() };
        {
            let mut s = fleet.sim.state();
            s.next_message += 1;
            let id = s.next_message;
            s.texts.insert(id, proposal.compose().unwrap());
            let pinned = s.the_pinned_message(id);
            s.pins.push(id);
            s.next_update += 1;
            let update = s.next_update;
            s.updates.push(json!({ "update_id": update, "message": { "message_id": 50_000 + update, "chat": { "id": CHAT }, "pinned_message": pinned } }));
        }
        for _ in 0..40 {
            fleet.a_round();
        }
        assert!(supervisor.heard().commands.is_empty(), "B9a: a resolution entry of a version the issuer does not speak is never resolved");
    }


    // ------------------------------------------------------------ the Telegram discussion, 2026-10-31

    use crate::routing::context::{CHOOSING_THE_PHONES_CHOICE, EVERY_LIVE_JOBS_REPORTING, ONE_JOBS_REPORTING, SENDING_THE_NEWEST_FRAME};
    use crate::routing::typed::{COULD_NOT_TELL_WHICH_JOB, NOTHING_TO_STOP, WHOLE_MINUTES};
    use crate::worker_state::{ASentMessage, WhatAMessageIsAbout};

    fn the_acted(fleet: &AFleet) -> Vec<(String, AnEntry)> {
        lock(&fleet.acted).clone()
    }

    fn the_others(holder: &str, names: &[&str]) -> Vec<String> {
        names.iter().filter(|n| **n != holder).map(|n| n.to_string()).collect()
    }

    /// The buttons on the newest message saying `text`, with their data.
    fn the_buttons_under(fleet: &AFleet, text: &str) -> (i64, Vec<(String, String)>) {
        let s = fleet.sim.state();
        let id = *s.texts.iter().filter(|(_, t)| t.as_str() == text).map(|(id, _)| id).max().expect("the message was sent");
        let rows = s.buttons.get(&id).and_then(|m| m["inline_keyboard"].as_array().cloned()).unwrap_or_default();
        (id, rows.iter().flat_map(|row| row.as_array().unwrap().iter().map(|b| (b["text"].as_str().unwrap().to_string(), b["callback_data"].as_str().unwrap().to_string()))).collect())
    }

    /// **`Telegram` R17: the holder puts the command list in place, once, and
    /// only where Telegram's differs; no other machine calls either method.**
    #[test]
    fn telegram_discussion_the_holder_sets_the_command_list_only_where_it_differs() {
        let (mut fleet, holder) = AFleet::settled(&["a", "b"]);
        for _ in 0..40 {
            fleet.a_round();
        }
        let calls = |fleet: &AFleet, name: &str, method: &str| fleet.sim.state().heard.iter().filter(|(c, m, _)| c == name && m == method).count();
        let other = if holder == "a" { "b" } else { "a" };
        assert_eq!(calls(&fleet, &holder, "setMyCommands"), 1, "set once, where the list differed");
        assert!(calls(&fleet, &holder, "getMyCommands") >= 1);
        assert_eq!(calls(&fleet, other, "getMyCommands") + calls(&fleet, other, "setMyCommands"), 0, "only the holder");
        assert_eq!(fleet.sim.state().commands, crate::routing::typed::the_command_list());
        assert!(!crate::routing::typed::the_command_list_differs(&fleet.sim.state().commands));

        // A new conversation whose list already matches: compared, never set.
        let mut matching = AFleet::new();
        matching.sim.state().commands = crate::routing::typed::the_command_list();
        matching.start("a");
        matching.rounds_until(60, |f| f.holder().is_some()).expect("it holds");
        for _ in 0..10 {
            matching.a_round();
        }
        assert_eq!(calls(&matching, "a", "setMyCommands"), 0);
        assert!(calls(&matching, "a", "getMyCommands") >= 1);
    }

    /// **`Telegram` R13a: `stop` with none, one and several jobs.** None is
    /// answered in words; one goes straight to D0's question on its owner;
    /// several are offered, the server after the job where two are offered,
    /// and a tap is a press of *Stop this job* for that job.
    #[test]
    fn telegram_discussion_stop_with_no_job_one_job_and_several() {
        let names = ["a", "b", "c"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let others = the_others(&holder, &names);
        fleet.sim.the_user_types(CHAT, "/stop");
        fleet.rounds_until(30, |f| f.said(NOTHING_TO_STOP) == 1).expect("none: said so");
        assert!(the_acted(&fleet).is_empty());

        *lock(&fleet.member(&others[0]).jobs.0) = vec![a_rendering_job(&others[0], "1")];
        fleet.sim.the_user_types(CHAT, "/stop@SmoozyBot");
        fleet.rounds_until(30, |f| !lock(&f.acted).is_empty()).expect("one: straight to its owner");
        let (owner, entry) = the_acted(&fleet)[0].clone();
        assert_eq!((owner, entry.action.as_str()), (others[0].clone(), crate::job_messages::ASK_TO_STOP_THIS_JOB));
        assert_eq!(entry.subjects, vec![format!("job-{}", others[0])]);

        *lock(&fleet.member(&others[1]).jobs.0) = vec![a_rendering_job(&others[1], "1")];
        fleet.sim.the_user_types(CHAT, "stop");
        fleet
            .rounds_until(30, |f| f.sim.state().texts.values().filter(|t| t.as_str() == WHICH_JOB).count() == 1 && !the_buttons_under(f, WHICH_JOB).1.is_empty())
            .expect("several: offered");
        let (question, buttons) = the_buttons_under(&fleet, WHICH_JOB);
        assert_eq!(buttons.len(), 2);
        assert!(buttons.iter().all(|(label, _)| label.contains(" — Server ")), "two servers: the server after the job: {buttons:?}");
        fleet.sim.the_user_taps(CHAT, question, &buttons[0].1);
        fleet.rounds_until(30, |f| lock(&f.acted).len() == 2).expect("the tap reached its owner");
        assert_eq!(the_acted(&fleet)[1].1.action, crate::job_messages::ASK_TO_STOP_THIS_JOB);
    }

    /// **`Telegram` R13b, want 9 of the product review: `pause` and `resume`
    /// over the gather, by server.** None that can take it is said in plain
    /// words, with a server too old for it named; one goes straight to its
    /// owner, as an instruction about no job; several are offered as one
    /// button per server under *Which server?*, and a tap reaches its owner.
    /// A reply to a job's message is read as no reply.
    #[test]
    fn want_9_pause_and_resume_with_no_server_one_and_several() {
        use crate::routing::context::{PAUSE_THE_QUEUE, RESUME_THE_QUEUE};
        use crate::routing::typed::{NO_QUEUE_IS_PAUSED, NO_QUEUE_TO_PAUSE, WHICH_SERVER};
        let names = ["a", "b", "c"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let others = the_others(&holder, &names);
        // Every machine an older program: none can take it, each is named.
        fleet.sim.the_user_types(CHAT, "/pause");
        fleet
            .rounds_until(30, |f| f.sim.said_to_the_user().iter().any(|(_, t)| t.starts_with(NO_QUEUE_TO_PAUSE)))
            .expect("none: said so");
        let answer = fleet.sim.said_to_the_user().into_iter().find(|(_, t)| t.starts_with(NO_QUEUE_TO_PAUSE)).unwrap().1;
        assert_eq!(answer.matches(": Update Smoozy on this server.").count(), 3, "{answer}");
        assert!(the_acted(&fleet).is_empty());

        // One server whose queue runs, the rest paused: straight to its owner.
        for name in &names {
            *lock(&fleet.member(name).jobs.1) = Some(true);
        }
        *lock(&fleet.member(&others[0]).jobs.1) = Some(false);
        fleet.sim.the_user_types(CHAT, "/pause@SmoozyBot");
        fleet.rounds_until(30, |f| !lock(&f.acted).is_empty()).expect("one: straight to its owner");
        let (owner, entry) = the_acted(&fleet)[0].clone();
        assert_eq!((owner, entry.action.as_str()), (others[0].clone(), PAUSE_THE_QUEUE));
        assert!(entry.subjects.is_empty(), "about no job: {:?}", entry.subjects);

        // Every queue running, typed with no reply: every server is offered.
        for name in &names {
            *lock(&fleet.member(name).jobs.1) = Some(false);
        }
        fleet.sim.the_user_types(CHAT, "pause");
        fleet
            .rounds_until(30, |f| f.sim.state().texts.values().filter(|t| t.as_str() == WHICH_SERVER).count() == 1 && !the_buttons_under(f, WHICH_SERVER).1.is_empty())
            .expect("several: offered");
        let (question, buttons) = the_buttons_under(&fleet, WHICH_SERVER);
        assert_eq!(buttons.iter().map(|(label, _)| label.as_str()).collect::<Vec<_>>(), ["Server A", "Server B", "Server C"]);
        let tapped = buttons.iter().find(|(label, _)| *label == format!("Server {}", others[1].to_uppercase())).unwrap().1.clone();
        fleet.sim.the_user_taps(CHAT, question, &tapped);
        fleet.rounds_until(30, |f| lock(&f.acted).len() == 2).expect("the tap reached its owner");
        let (owner, entry) = the_acted(&fleet)[1].clone();
        assert_eq!((owner, entry.action.as_str()), (others[1].clone(), PAUSE_THE_QUEUE));
        assert_eq!(fleet.said(COULD_NOT_TELL_WHICH_JOB), 0);

        // `resume` with nothing paused.
        fleet.sim.the_user_types(CHAT, "/resume");
        fleet.rounds_until(30, |f| f.said(NO_QUEUE_IS_PAUSED) == 1).expect("nothing paused: said so");
        // And with one paused.
        *lock(&fleet.member(&holder).jobs.1) = Some(true);
        fleet.sim.the_user_types(CHAT, "/resume");
        fleet.rounds_until(30, |f| lock(&f.acted).len() == 3).expect("one paused: straight to its owner");
        let (owner, entry) = the_acted(&fleet)[2].clone();
        assert_eq!((owner, entry.action.as_str()), (holder.clone(), RESUME_THE_QUEUE));
    }

    /// **`Telegram` R13b as revised 2026-11-30: replying `/pause` or `/resume`
    /// to any message from a server acts on that server directly** without
    /// asking *Which server?*, even when several servers could take it; a reply
    /// to a bot-wide `NoJob` message or an unclaimed older message falls back
    /// to the normal gather (never *Could not tell which job*).
    #[test]
    fn want_9_pause_and_resume_as_a_reply_act_on_that_server_directly() {
        use crate::routing::context::{PAUSE_THE_QUEUE, RESUME_THE_QUEUE};
        use crate::routing::typed::WHICH_SERVER;
        use crate::worker_state::WhatAMessageIsAbout;
        let names = ["a", "b", "c"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let others = the_others(&holder, &names);
        for name in &names {
            *lock(&fleet.member(name).jobs.1) = Some(false);
        }
        // 1. Replying `/pause` to a job message sent by others[0] pauses
        //    others[0] directly, with no *Which server?* ask.
        let job_msg = a_message_registered_on(&mut fleet, &others[0], about_the_job_of(&others[0]));
        fleet.sim.the_user_replies_with(job_msg, "/pause", None);
        fleet.rounds_until(30, |f| lock(&f.acted).len() == 1).expect("job reply paused its server");
        let (owner, entry) = the_acted(&fleet)[0].clone();
        assert_eq!((owner, entry.action.as_str()), (others[0].clone(), PAUSE_THE_QUEUE));
        assert_eq!(fleet.said(WHICH_SERVER), 0, "asked Which server? despite reply");

        // 2. Replying `/resume` to a server-level message (`ThisServer`, e.g.
        //    *Queue paused.* or an idle notice) from others[1] resumes
        //    others[1] directly even when all servers are paused.
        for name in &names {
            *lock(&fleet.member(name).jobs.1) = Some(true);
        }
        let server_msg = a_message_registered_on(&mut fleet, &others[1], WhatAMessageIsAbout::ThisServer);
        fleet.sim.the_user_replies_with(server_msg, "/resume", None);
        fleet.rounds_until(30, |f| lock(&f.acted).len() == 2).expect("server reply resumed its server");
        let (owner, entry) = the_acted(&fleet)[1].clone();
        assert_eq!((owner, entry.action.as_str()), (others[1].clone(), RESUME_THE_QUEUE));
        assert_eq!(fleet.said(WHICH_SERVER), 0, "asked Which server? despite ThisServer reply");

        // 3. Replying `/pause` to the holder's own status message (even while
        //    idle) pauses the holder directly.
        for name in &names {
            *lock(&fleet.member(name).jobs.1) = Some(false);
        }
        let status_msg = 77_001;
        fleet.member(&holder).store.record_the_status_message(status_msg).unwrap();
        fleet.sim.the_user_replies_with(status_msg, "/pause", None);
        fleet.rounds_until(30, |f| lock(&f.acted).len() == 3).expect("status reply paused holder");
        let (owner, entry) = the_acted(&fleet)[2].clone();
        assert_eq!((owner, entry.action.as_str()), (holder.clone(), PAUSE_THE_QUEUE));
        assert_eq!(fleet.said(WHICH_SERVER), 0);

        // 4. Replying `/pause` to a bot-wide `NoJob` message immediately falls
        //    back to asking *Which server?*.
        let bot_msg = a_message_registered_on(&mut fleet, &holder, WhatAMessageIsAbout::NoJob);
        fleet.sim.the_user_replies_with(bot_msg, "/pause", None);
        fleet
            .rounds_until(30, |f| f.sim.state().texts.values().filter(|t| t.as_str() == WHICH_SERVER).count() == 1)
            .expect("NoJob reply fell back to Which server?");
        assert_eq!(fleet.said(COULD_NOT_TELL_WHICH_JOB), 0);

        // 5. Replying `/pause` to an unclaimed older message falls back to
        //    asking *Which server?* once the reply resolution expires.
        fleet.sim.the_user_replies_with(90_000, "/pause", None);
        fleet
            .rounds_until(60, |f| f.sim.state().texts.values().filter(|t| t.as_str() == WHICH_SERVER).count() == 2)
            .expect("unclaimed reply fell back to Which server? after expiry");
        assert_eq!(fleet.said(COULD_NOT_TELL_WHICH_JOB), 0);
    }

    /// **`Telegram` R13b on the owner, want 9 of the product review: the
    /// pause goes through the supervisor's one command path, and the chat is
    /// told** — the server's name, then *Queue paused.*; `resume` the same.
    #[test]
    fn want_9_the_owner_pauses_its_queue_and_says_so() {
        let mut fleet = AFleet::new();
        let supervisor = AStandInSupervisor::default();
        fleet.start("a");
        fleet.rounds_until(60, |f| f.holder().is_some()).expect("a holds");
        fleet.start_with("b", Some(supervisor.clone()));
        *lock(&fleet.member("a").jobs.1) = Some(true);
        *lock(&fleet.member("b").jobs.1) = Some(false);
        fleet
            .rounds_until(60, |f| f.sim.the_board_on_top().is_some_and(|b| b.roster.len() == 2))
            .expect("both on the roster");
        fleet.sim.the_user_types(CHAT, "/pause");
        fleet.rounds_until(60, |f| f.said("Server B\nQueue paused.") == 1).expect("the owner said so");
        assert!(supervisor.heard().the_queue_is_paused);
        assert!(supervisor.heard().commands.iter().any(|c| c.starts_with("pause the queue under ")), "{:?}", supervisor.heard().commands);
        *lock(&fleet.member("a").jobs.1) = Some(false);
        *lock(&fleet.member("b").jobs.1) = Some(true);
        fleet.sim.the_user_types(CHAT, "/resume");
        fleet.rounds_until(60, |f| f.said("Server B\nQueue resumed.") == 1).expect("the owner said so");
        assert!(!supervisor.heard().the_queue_is_paused);
    }

    /// **`Telegram` R13a: `frame` alone asks for the newest frame**, its own
    /// action and no number.
    #[test]
    fn telegram_discussion_frame_alone_is_the_newest_frame() {
        let (mut fleet, holder) = AFleet::settled(&["a", "b"]);
        let owner = the_others(&holder, &["a", "b"]).remove(0);
        *lock(&fleet.member(&owner).jobs.0) = vec![a_rendering_job(&owner, "1")];
        fleet.sim.the_user_types(CHAT, "/frame");
        fleet.rounds_until(30, |f| !lock(&f.acted).is_empty()).expect("routed to its one job");
        let entry = the_acted(&fleet)[0].1.clone();
        assert_eq!(entry.action, SENDING_THE_NEWEST_FRAME);
        assert!(entry.payload.get("frame").is_none(), "no number rides it: {}", entry.payload);
    }

    /// **Telegram when things aren't ideal, problem 7 (`Telegram` R15 as
    /// changed 2026-11-13): `/frame -5` sends frame −5** of the one job. It
    /// failed before: *Unknown request.*
    #[test]
    fn not_ideal_7_a_frame_below_zero_is_asked_for() {
        let (mut fleet, holder) = AFleet::settled(&["a", "b"]);
        let owner = the_others(&holder, &["a", "b"]).remove(0);
        *lock(&fleet.member(&owner).jobs.0) = vec![a_rendering_job(&owner, "1")];
        fleet.sim.the_user_types(CHAT, "/frame -5");
        fleet.rounds_until(30, |f| !lock(&f.acted).is_empty()).expect("routed to its one job");
        let entry = the_acted(&fleet)[0].1.clone();
        assert_eq!(entry.action, SENDING_A_FRAME);
        assert_eq!(entry.payload["frame"], json!(-5));
        assert_eq!(fleet.said(NOT_A_REQUEST), 0);
    }

    /// **Telegram when things aren't ideal, problems 6 and 8 (`Telegram` R15
    /// and P6a as changed 2026-11-13).** An edited command is answered *Edits
    /// are ignored. Send it again.* and acted on in no other way; an edit that
    /// is no command, and a bot's edit, are dismissed with nothing said.
    /// Before, edits were never asked for, so nothing was said.
    #[test]
    fn not_ideal_8_an_edited_command_is_answered_and_not_acted_on() {
        let (mut fleet, holder) = AFleet::settled(&["a"]);
        *lock(&fleet.member(&holder).jobs.0) = vec![a_rendering_job(&holder, "1")];
        fleet.sim.an_update(json!({ "edited_message": { "message_id": 90_020, "chat": { "id": CHAT }, "from": { "is_bot": false },
            "text": "/frame 120", "date": 1, "edit_date": 2 } }));
        fleet.sim.an_update(json!({ "edited_message": { "message_id": 90_021, "chat": { "id": CHAT }, "from": { "is_bot": false },
            "text": "hello there", "date": 1, "edit_date": 2 } }));
        fleet.sim.an_update(json!({ "edited_message": { "message_id": 90_022, "chat": { "id": CHAT }, "from": { "is_bot": true },
            "text": "status", "date": 1, "edit_date": 2 } }));
        fleet.rounds_until(20, |f| f.said(crate::routing::typed::AN_EDIT_IS_IGNORED) == 1).expect("the edit was answered");
        for _ in 0..10 {
            fleet.a_round();
        }
        let said: Vec<String> = fleet.sim.said_to_the_user().into_iter().map(|(_, t)| t).collect();
        assert_eq!(said, vec![crate::routing::typed::AN_EDIT_IS_IGNORED.to_string()], "{said:?}");
        assert!(lock(&fleet.acted).is_empty(), "nothing was acted on");
        let asked = fleet.sim.state().heard.iter().rev().find(|(_, m, _)| m == "getUpdates").map(|(_, _, f)| f["allowed_updates"].clone());
        assert_eq!(asked, Some(json!(["message", "callback_query", "edited_message"])));
    }

    /// **`Telegram` R1a, widened: `/frame`, `/stop` and `/reporting` sent as
    /// replies to a job's message act on that job, on another server and on
    /// the listening one.**
    #[test]
    fn telegram_discussion_replies_act_on_the_replied_to_job_on_either_server() {
        let (mut fleet, holder) = AFleet::settled(&["a", "b"]);
        let other = the_others(&holder, &["a", "b"]).remove(0);
        for name in [holder.clone(), other.clone()] {
            *lock(&fleet.member(&name).jobs.0) = vec![a_rendering_job(&name, "1")];
        }
        let on = |fleet: &mut AFleet, name: &str, frame: Option<i64>| {
            let message = fleet.sim.a_message_from_the_bot(&format!("a message about job-{name}"));
            let line = ASentMessage {
                message,
                conversation: CHAT,
                about: WhatAMessageIsAbout::AJob { job: format!("job-{name}"), generation: Some("1".into()), frame, layer: None },
            };
            fleet.member(name).store.register_a_sent_message(line).unwrap();
            message
        };
        for name in [other.clone(), holder.clone()] {
            let picture = on(&mut fleet, &name, Some(33));
            let before = the_acted(&fleet).len();
            fleet.sim.the_user_replies_with(picture, "/frame", None);
            fleet.sim.the_user_replies_with(picture, "/stop", None);
            fleet.sim.the_user_replies_with(picture, "/reporting 10", None);
            fleet.rounds_until(40, |f| lock(&f.acted).len() == before + 3).expect("all three reached the job's own server");
            let acted = the_acted(&fleet)[before..].to_vec();
            assert!(acted.iter().all(|(owner, e)| *owner == name && e.subjects == vec![format!("job-{name}")]), "{acted:?}");
            let by = |action: &str| acted.iter().find(|(_, e)| e.action == action).map(|(_, e)| e.clone()).unwrap_or_else(|| panic!("{action}: {acted:?}"));
            assert_eq!(by(crate::routing::context::SENDING_A_FRAME).payload["frame"], json!(33), "a reply to a picture sends that frame");
            by(crate::job_messages::ASK_TO_STOP_THIS_JOB);
            assert_eq!(by(ONE_JOBS_REPORTING).payload["value"], json!({ "APictureEveryFewMinutes": { "minutes": 10 } }));
        }
        assert!(the_acted(&fleet).iter().all(|(_, e)| e.action != EVERY_LIVE_JOBS_REPORTING), "a reply never changes every job");
    }

    /// **`Telegram` R1a, widened: a reply to the pinned note, to the bot's own
    /// answer or to the user's own message is handled at once as no reply**
    /// — here, with one job live, `/stop` going straight to its question — and
    /// nothing waits for a deadline.
    #[test]
    fn telegram_discussion_a_reply_to_the_pinned_note_or_the_bots_own_answer_is_as_no_reply() {
        let (mut fleet, holder) = AFleet::settled(&["a"]);
        *lock(&fleet.member("a").jobs.0) = vec![a_rendering_job("a", "1")];
        let board = fleet.member(&holder).store.the_board().unwrap().expect("the holder's board");
        fleet.sim.the_user_replies_with(board, "/stop", None);
        let rounds = fleet.rounds_until(30, |f| !lock(&f.acted).is_empty()).expect("as no reply");
        assert!(rounds < 5, "at once, not after the ten-second deadline: {rounds} rounds");
        assert_eq!(the_acted(&fleet)[0].1.action, crate::job_messages::ASK_TO_STOP_THIS_JOB);

        // The bot's own answer, registered by the listener as about no job.
        lock(&fleet.member("a").jobs.0).clear();
        fleet.sim.the_user_types(CHAT, "/stop");
        fleet.rounds_until(30, |f| f.said(NOTHING_TO_STOP) == 1).expect("answered");
        let answer = fleet.sim.said_to_the_user().iter().rev().find(|(_, t)| t == NOTHING_TO_STOP).unwrap().0;
        assert!(matches!(
            fleet.member("a").store.the_sent_message(answer).unwrap(),
            Some(ASentMessage { about: WhatAMessageIsAbout::NoJob, .. })
        ));
        fleet.sim.the_user_replies_with(answer, "/stop", None);
        let rounds = fleet.rounds_until(30, |f| f.said(NOTHING_TO_STOP) == 2).expect("as no reply");
        assert!(rounds < 5, "at once: {rounds} rounds");

        // The user's own message, where the reply shows it.
        fleet.sim.the_user_replies_with(90_000, "/stop", Some(true));
        let rounds = fleet.rounds_until(30, |f| f.said(NOTHING_TO_STOP) == 3).expect("as no reply");
        assert!(rounds < 5, "at once: {rounds} rounds");
        assert_eq!(fleet.said(COULD_NOT_TELL_WHICH_JOB), 0);
    }

    /// **`Telegram` R1a, widened: a reply nobody claims** — a message of a
    /// server that is gone, or from before the register — **fails closed for
    /// `/stop` and `/reporting`**, and nothing is done; `/frame` falls back as
    /// it always has.
    #[test]
    fn telegram_discussion_a_reply_to_an_unknown_message_fails_closed_for_stop_and_reporting() {
        let (mut fleet, holder) = AFleet::settled(&["a", "b"]);
        let other = the_others(&holder, &["a", "b"]).remove(0);
        *lock(&fleet.member(&other).jobs.0) = vec![a_rendering_job(&other, "1")];
        let unknown = fleet.sim.a_message_from_the_bot("a message nobody registered");
        fleet.sim.the_user_replies_with(unknown, "/stop", None);
        fleet.rounds_until(40, |f| f.said(COULD_NOT_TELL_WHICH_JOB) == 1).expect("failed closed");
        fleet.sim.the_user_replies_with(unknown, "/reporting 10", None);
        fleet.rounds_until(40, |f| f.said(COULD_NOT_TELL_WHICH_JOB) == 2).expect("failed closed");
        for _ in 0..10 {
            fleet.a_round();
        }
        assert!(the_acted(&fleet).is_empty(), "nothing was stopped or changed: {:?}", the_acted(&fleet));
        assert_eq!(fleet.said(WHICH_JOB), 0, "never widened to Which job?");
        fleet.sim.the_user_replies_with(unknown, "/frame", None);
        fleet.rounds_until(40, |f| !lock(&f.acted).is_empty()).expect("`/frame` fell back to its one job");
        assert_eq!(the_acted(&fleet)[0].1.action, SENDING_THE_NEWEST_FRAME);
    }

    /// **`Telegram` V1d: `/reporting` asks with five buttons; a tap, or
    /// `/reporting 10`, tells every machine that can take it — itself
    /// included — and one reply names the machine not reached and the one
    /// that needs an update.** A number outside 1 to 60 is refused.
    #[test]
    fn telegram_discussion_the_phones_choice_reaches_every_machine_and_one_reply_names_the_rest() {
        let names = ["a", "b", "c", "d"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let others = the_others(&holder, &names);
        let (fine, older, gone) = (others[0].clone(), others[1].clone(), others[2].clone());
        fleet.member(&older).router.as_if_older_than_the_phones_choice();
        fleet.member(&gone).alive = false;

        fleet.sim.the_user_types(CHAT, "/reporting 61");
        fleet.rounds_until(20, |f| f.said(WHOLE_MINUTES) == 1).expect("refused with the range");

        fleet.sim.the_user_types(CHAT, "/reporting");
        let ask = format!("{}\n{}", crate::routing::THE_PHONES_ASK, crate::routing::FOR_OTHER_MINUTES);
        fleet.rounds_until(20, |f| f.said(&ask) == 1 && !the_buttons_under(f, &ask).1.is_empty()).expect("the ask");
        let (message, buttons) = the_buttons_under(&fleet, &ask);
        let labels: Vec<&str> = buttons.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["Everything", "Pictures only", "A picture every 5 minutes", "Alerts only", "Off"]);
        fleet.sim.the_user_taps(CHAT, message, &buttons[3].1);
        let display = |name: &str| format!("Server {}", name.to_uppercase());
        let reply = format!(
            "Reporting set to \u{201c}Alerts only\u{201d} for every job and new jobs.\nNot reached: {}. Its jobs were not changed.\n{}: not changed. Update Smoozy on this server.",
            display(&gone),
            display(&older)
        );
        fleet.rounds_until(60, |f| f.said(&reply) == 1).unwrap_or_else(|| panic!("the one reply: {:?}", fleet.sim.said_to_the_user()));
        let told: Vec<(String, AnEntry)> = the_acted(&fleet).into_iter().filter(|(_, e)| e.action == EVERY_LIVE_JOBS_REPORTING).collect();
        let mut machines: Vec<String> = told.iter().map(|(m, _)| m.clone()).collect();
        machines.sort();
        let mut expected = vec![holder.clone(), fine.clone()];
        expected.sort();
        assert_eq!(machines, expected, "the holder and the machine that can take it, never the older or the gone");
        assert!(told.iter().all(|(_, e)| e.payload["value"] == json!("OnlyWhatNeedsAnAnswer") && e.payload["operation"] == told[0].1.payload["operation"]));
        assert_eq!(told[0].1.payload["date"], json!(1_730_000_000 + message), "a tap takes its ask's date");
        assert!(the_acted(&fleet).iter().any(|(_, e)| e.action == CHOOSING_THE_PHONES_CHOICE), "the press itself is recorded");

        // **B14, 2026-10-31 (the twenty-sixth notes, note 2)**: the gone
        // machine was named once, by the round above, and is off the roster,
        // so the second round neither asks it nor names it.
        fleet.sim.the_user_types(CHAT, "/reporting 10");
        let typed = format!(
            "Reporting set to \u{201c}A picture every 10 minutes\u{201d} for every job and new jobs.\n{}: not changed. Update Smoozy on this server.",
            display(&older)
        );
        fleet.rounds_until(60, |f| f.said(&typed) == 1).expect("the second reply");
    }

    /// **Telegram when things aren't ideal, problem 3 (`Telegram` V1d as
    /// changed 2026-11-13): a choice tapped on an older ask counts from when
    /// it was tapped.** `/reporting` asks; `/reporting 10` is typed after it;
    /// then *Everything* is tapped on the older ask. The tap's round carries
    /// a moment later than the typed one, so it is the newest choice and the
    /// default. Before, it carried the ask's own date, earlier than the typed
    /// one, and the default stayed at ten minutes.
    #[test]
    fn not_ideal_3_a_choice_tapped_on_an_older_ask_is_the_newest() {
        let (mut fleet, _) = AFleet::settled(&["a"]);
        // This test dates the typed reply relative to the ask's simulated
        // Telegram date. Bring that clock forward to the settled fleet's time.
        let elapsed = fleet.clock.now().as_secs() as i64;
        {
            let mut telegram = fleet.sim.state();
            telegram.next_message = telegram.next_message.max(elapsed);
        }
        fleet.sim.the_user_types(CHAT, "/reporting");
        let ask = format!("{}\n{}", crate::routing::THE_PHONES_ASK, crate::routing::FOR_OTHER_MINUTES);
        fleet.rounds_until(20, |f| f.said(&ask) == 1 && !the_buttons_under(f, &ask).1.is_empty()).expect("the ask");
        let (message, buttons) = the_buttons_under(&fleet, &ask);
        let typed_at = 1_730_000_000 + message + 1;
        fleet.sim.an_update(json!({ "message": { "message_id": 90_003, "chat": { "id": CHAT }, "text": "/reporting 10", "date": typed_at } }));
        let typed = "Reporting set to \u{201c}A picture every 10 minutes\u{201d} for every job and new jobs.";
        fleet.rounds_until(60, |f| f.said(typed) == 1).expect("the typed choice was set");
        // Time passes on Telegram's clock here, which moves with each message.
        for _ in 0..3 {
            fleet.sim.a_message_from_the_bot("a later message");
        }
        for _ in 0..40 {
            fleet.a_round();
        }
        fleet.sim.the_user_taps(CHAT, message, &buttons[0].1);
        let tapped = "Reporting set to \u{201c}Everything\u{201d} for every job and new jobs.";
        fleet.rounds_until(60, |f| f.said(tapped) == 1).expect("the tapped choice was set");
        let dates: Vec<i64> = the_acted(&fleet)
            .into_iter()
            .filter(|(_, e)| e.action == EVERY_LIVE_JOBS_REPORTING && e.payload["value"] == json!("Everything"))
            .map(|(_, e)| e.payload["date"].as_i64().unwrap())
            .collect();
        assert!(!dates.is_empty());
        assert!(dates.iter().all(|d| *d > typed_at), "the tap is dated after the typed choice: {dates:?}, typed at {typed_at}");
    }

    // ------------------------------------------------------------ the twenty-sixth notes, 2026-10-31

    /// **The twenty-sixth notes, note 3 (`Telegram` C1b and V1b as changed
    /// 2026-10-31): the reply to *Status* offers no Stop**, though a job it
    /// names is rendering. Creator-stated: *"/status should not offer to stop
    /// jobs."* Before, the reply was edited to carry *Stop {server} — {job}*
    /// for every live job.
    #[test]
    fn twenty_sixth_3_the_status_reply_offers_no_stop() {
        let names = ["a", "b", "c"];
        let (mut fleet, holder) = AFleet::settled(&names);
        for name in the_others(&holder, &names) {
            *lock(&fleet.member(&name).jobs.0) = vec![a_rendering_job(&name, "1")];
        }
        fleet.sim.the_user_types(CHAT, "/status");
        fleet.rounds_until(30, |f| !f.sim.said_to_the_user().is_empty()).expect("the reply was sent");
        for _ in 0..10 {
            fleet.a_round();
        }
        let said = fleet.sim.said_to_the_user();
        assert_eq!(said.len(), 1, "one message: {said:?}");
        assert!(said[0].1.contains("· frame 12 of 40 · 30%"), "it names the rendering jobs: {said:?}");
        let (_, buttons) = the_buttons_under(&fleet, &said[0].1);
        assert!(buttons.is_empty(), "no Stop on the reply to Status: {buttons:?}");
        let records = fleet.member(&holder).store.the_action_contexts_bound_to(said[0].0).unwrap();
        assert!(records.is_empty(), "and no Stop record for it: {records:?}");
    }

    /// **R10 as changed 2026-12-01 — `/status` offers *Resume queue* for a
    /// paused server**, one button per paused server with the server named
    /// where the reply covers several, after *Find running jobs* where both
    /// apply; a tap reaches that server as R13b's resume; *Find running jobs*
    /// done leaves the Resume buttons; nothing paused offers none. Note 4 on
    /// the 2026-12-01 Mac test copy, Creator-stated.
    #[test]
    fn mac_note_4_status_offers_resume_for_a_paused_queue() {
        use crate::routing::context::RESUME_THE_QUEUE;
        use crate::worker_state::AJobsMessage;
        let names = ["a", "b", "c"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let others = the_others(&holder, &names);
        let the_status_buttons = |fleet: &AFleet| -> Option<(i64, Vec<(String, String)>)> {
            let state = fleet.sim.state();
            state.buttons.iter().filter_map(|(&message, buttons)| {
                let rows: Vec<(String, String)> = buttons["inline_keyboard"].as_array()?.iter()
                    .flat_map(|row| row.as_array().cloned().unwrap_or_default())
                    .map(|b| (b["text"].as_str().unwrap_or_default().to_string(), b["callback_data"].as_str().unwrap_or_default().to_string()))
                    .collect();
                rows.iter().any(|(text, _)| text.starts_with("Resume queue") || text == "Find running jobs").then_some((message, rows))
            }).max_by_key(|(message, _)| *message)
        };

        // Nothing paused: no Resume, and no buttons at all.
        for name in &names {
            *lock(&fleet.member(name).jobs.1) = Some(false);
        }
        fleet.sim.the_user_types(CHAT, "/status");
        fleet.rounds_until(40, |f| f.sim.said_to_the_user().iter().filter(|(_, t)| t.contains("Idle.")).count() >= 1)
            .expect("the status was answered");
        for _ in 0..6 {
            fleet.a_round();
        }
        assert!(the_status_buttons(&fleet).is_none(), "nothing paused offers nothing");

        // One paused, with a job waiting: the line says why, and Resume names the server.
        *lock(&fleet.member(&others[0]).jobs.1) = Some(true);
        let mut waiting = a_rendering_job(&others[0], "1");
        waiting.rendering = None;
        waiting.waiting = Some(crate::routing::gather::AJobWaits::Queued);
        *lock(&fleet.member(&others[0]).jobs.0) = vec![waiting];
        fleet.sim.the_user_types(CHAT, "/status");
        fleet.rounds_until(40, |f| the_status_buttons(f).is_some()).expect("the status offers Resume");
        let (summary, buttons) = the_status_buttons(&fleet).unwrap();
        let server = format!("Server {}", others[0].to_uppercase());
        assert_eq!(buttons.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>(), [format!("Resume queue — {server}")]);
        assert!(fleet.sim.state().texts[&summary].contains("Waiting. Queue paused."), "{}", fleet.sim.state().texts[&summary]);
        fleet.sim.the_user_taps(CHAT, summary, &buttons[0].1);
        fleet.rounds_until(40, |f| !lock(&f.acted).is_empty()).expect("the tap reached the paused server");
        let (owner, entry) = the_acted(&fleet)[0].clone();
        assert_eq!((owner, entry.action.as_str()), (others[0].clone(), RESUME_THE_QUEUE));
        assert!(entry.subjects.is_empty(), "about no job: {:?}", entry.subjects);

        // A rendering card on the holder and two paused servers: Find first,
        // then one Resume each; Find done leaves the Resumes.
        *lock(&fleet.member(&others[1]).jobs.1) = Some(true);
        let job = a_rendering_job(&holder, "1");
        let card = fleet.sim.a_message_from_the_bot("the live card");
        let member = fleet.member(&holder);
        member.store.register_a_sent_message(ASentMessage {
            message: card, conversation: CHAT,
            about: WhatAMessageIsAbout::AJob { job: job.job.clone(), generation: None, frame: None, layer: None },
        }).unwrap();
        member.store.record_a_jobs_message(AJobsMessage { job: job.job.clone(), generation: "1".into(), message: card }).unwrap();
        *lock(&member.jobs.0) = vec![job];
        fleet.sim.the_user_types(CHAT, "/status");
        fleet.rounds_until(40, |f| the_status_buttons(f).is_some_and(|(m, _)| m > summary)).expect("a new status with both");
        let (summary, buttons) = the_status_buttons(&fleet).unwrap();
        let mut resumes = vec![
            format!("Resume queue — Server {}", others[0].to_uppercase()),
            format!("Resume queue — Server {}", others[1].to_uppercase()),
        ];
        resumes.sort();
        let texts: Vec<String> = buttons.iter().map(|(t, _)| t.clone()).collect();
        assert_eq!(texts[0], "Find running jobs");
        let mut rest = texts[1..].to_vec();
        rest.sort();
        assert_eq!(rest, resumes);
        let find = buttons[0].1.clone();
        fleet.sim.the_user_taps(CHAT, summary, &find);
        fleet.rounds_until(40, |f| f.sim.state().buttons.get(&summary).and_then(|b| b["inline_keyboard"].as_array().map(|r| r.len())) == Some(2))
            .expect("Find running jobs done, the two Resumes kept");
        let kept = the_status_buttons(&fleet).unwrap().1;
        let mut kept: Vec<String> = kept.into_iter().map(|(t, _)| t).collect();
        kept.sort();
        assert_eq!(kept, resumes);
    }

    /// R10: the shortcut links the original cards for the currently rendering jobs.
    #[test]
    fn status_finds_existing_running_job_cards_without_copying_or_replaying_them() {
        use crate::worker_state::AJobsMessage;
        let (mut fleet, holder) = AFleet::settled(&["a", "b", "c"]);
        let others = the_others(&holder, &["a", "b", "c"]);
        let save_card = |fleet: &mut AFleet, name: &str, card_generation: &str, conversation: i64| {
            let job = a_rendering_job(name, "1");
            let text = format!("{} has its original live card", job.label);
            let message = fleet.sim.a_message_from_the_bot(&text);
            let member = fleet.member(name);
            member.store.register_a_sent_message(ASentMessage {
                message, conversation,
                about: WhatAMessageIsAbout::AJob { job: job.job.clone(), generation: None, frame: None, layer: None },
            }).unwrap();
            member.store.record_a_jobs_message(AJobsMessage {
                job: job.job.clone(), generation: card_generation.into(), message,
            }).unwrap();
            *lock(&member.jobs.0) = vec![job];
            message
        };
        let one = save_card(&mut fleet, &holder, "1", CHAT);
        let two = save_card(&mut fleet, &others[0], "1", CHAT);
        let old = save_card(&mut fleet, &others[1], "0", CHAT);
        fleet.sim.the_user_types(CHAT, "/status");
        let button = "Find running jobs";
        let the_summary = |fleet: &AFleet| {
            let state = fleet.sim.state();
            state.buttons.iter().find_map(|(&message, buttons)| {
                let found = buttons["inline_keyboard"].as_array()?.first()?.as_array()?.first()?;
                (found["text"] == button).then(|| (message, found["callback_data"].as_str().unwrap().to_string()))
            })
        };
        fleet.rounds_until(40, |f| the_summary(f).is_some()).expect("the status has a shortcut");
        let (summary, token) = the_summary(&fleet).unwrap();
        assert_eq!(fleet.member(&holder).store.the_action_contexts_bound_to(summary).unwrap()[0].action, crate::routing::context::FIND_RUNNING_JOBS);
        // A copied callback fails closed because it is bound to the summary.
        fleet.sim.the_user_taps(CHAT, old, &token);
        fleet.rounds_until(40, |f| f.said(crate::routing::typed::A_BUTTON_THAT_EXPIRED) == 1).expect("the copied button expired");
        let native_replies = |fleet: &AFleet| {
            let found = fleet.sim.state().heard.iter().filter_map(|(_, method, fields)| {
                if method != "sendMessage" {
                    return None;
                }
                let message = fields.pointer("/reply_parameters/message_id").and_then(Value::as_i64)?;
                assert_eq!(fields["chat_id"], CHAT);
                assert_eq!(fields["disable_notification"], true);
                assert!(!fields["text"].as_str().unwrap().is_empty());
                Some(message)
            }).collect::<Vec<_>>();
            found
        };
        assert!(native_replies(&fleet).is_empty());
        fleet.sim.the_user_taps(CHAT, summary, &token);
        fleet.sim.the_user_taps(CHAT, summary, &token);
        fleet.rounds_until(40, |f| native_replies(f).len() == 2).expect("one native reply for each running card");
        for _ in 0..8 {
            fleet.a_round();
        }
        let mut replied = native_replies(&fleet);
        replied.sort_unstable();
        assert_eq!(replied, [one, two]);
        assert!(the_summary(&fleet).is_none(), "the finished shortcut is removed from the summary");
        assert!(the_acted(&fleet).iter().all(|(_, action)| action.action == crate::routing::context::FIND_RUNNING_JOBS));

        fleet.sim.the_user_types(CHAT, "/status");
        fleet.rounds_until(40, |f| the_summary(f).is_some()).expect("a new summary has its own shortcut");
        let (summary, token) = the_summary(&fleet).unwrap();
        lock(&fleet.member(&holder).jobs.0).clear();
        fleet.sim.state().texts.remove(&two);
        let (old_attempts, old_answers) = (native_replies(&fleet).len(), fleet.said("No running job messages are available."));
        fleet.sim.the_user_taps(CHAT, summary, &token);
        fleet.rounds_until(40, |f| f.said("No running job messages are available.") > old_answers)
            .expect("the tap rechecks ended jobs and answers once when the remaining card was deleted");
        assert_eq!(native_replies(&fleet)[old_attempts..], [two], "only the still-running card was tried");
    }

    /// **The twenty-sixth notes, note 2 (`Telegram` B14 as written
    /// 2026-10-31): a server that does not answer a gather is named as not
    /// answering once, and is then off the roster until it is heard from
    /// again.** One server is gone for good; another is silent for one
    /// *Status* and comes back by its own announcement. Creator-stated:
    /// *"/status … talks about servers that do not exist."* Before, nothing
    /// took a silent server off, and every *Status* named it again.
    #[test]
    fn twenty_sixth_2_a_silent_server_is_named_once_and_a_live_one_puts_itself_back() {
        let names = ["a", "b", "c", "d"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let others = the_others(&holder, &names);
        let (gone, slow, steady) = (others[0].clone(), others[1].clone(), others[2].clone());
        for name in [&slow, &steady] {
            *lock(&fleet.member(name).jobs.0) = vec![a_rendering_job(name, "1")];
        }
        let upper = |name: &str| name.to_uppercase();
        let listed = |fleet: &AFleet, name: &str| {
            let holder = fleet.members.iter().find(|m| m.listener.is_holding()).expect("one machine holds");
            holder.listener.the_board_as_last_read().is_some_and(|b| b.roster.iter().any(|r| r.machine == the_machine(name)))
        };
        fleet.member(&gone).alive = false;
        fleet.member(&slow).alive = false;

        // 1. Both silent servers are named once.
        fleet.sim.the_user_types(CHAT, "/status");
        fleet.rounds_until(30, |f| !f.sim.said_to_the_user().is_empty()).expect("the first reply");
        let first = fleet.sim.said_to_the_user()[0].1.clone();
        assert!(first.contains(&format!("Server {}\nDid not answer.", upper(&gone))), "{first}");
        assert!(first.contains(&format!("Server {}\nDid not answer.", upper(&slow))), "{first}");
        assert!(first.contains(&format!("Server {}\nJob {} · frame 12 of 40 · 30%", upper(&steady), upper(&steady))), "{first}");
        fleet.rounds_until(5, |f| !listed(f, &gone) && !listed(f, &slow)).expect("both are off the roster at the holder's next board edit");
        assert!(listed(&fleet, &holder) && listed(&fleet, &steady), "the servers that answered stay");

        // 2. The live one puts itself back by its own announcement; the gone
        // one stays off.
        fleet.member(&slow).alive = true;
        fleet.rounds_until(120, |f| listed(f, &slow)).expect("the live server announced itself back");
        assert!(!listed(&fleet, &gone), "nothing puts the gone server back");

        // 3. The next Status names the live one and says nothing of the gone one.
        let before = fleet.sim.said_to_the_user().len();
        fleet.sim.the_user_types(CHAT, "/status");
        fleet.rounds_until(30, |f| f.sim.said_to_the_user().len() > before).expect("the second reply");
        for _ in 0..10 {
            fleet.a_round();
        }
        let said = fleet.sim.said_to_the_user();
        assert_eq!(said.len(), before + 1, "one more message: {said:?}");
        let second = &said[before].1;
        assert!(!second.contains("Did not answer."), "{second}");
        assert!(!second.contains(&format!("Server {}", upper(&gone))), "the gone server is not named again: {second}");
        assert!(second.contains(&format!("Server {}\nJob {} · frame 12 of 40 · 30%", upper(&slow), upper(&slow))), "{second}");
        assert!(second.contains(&format!("Server {}\nIdle.", upper(&holder))), "{second}");
    }


    // ------------------------------------------------------------ the Creator's notes on the test copy, 2026-11-12: notes 8, 9 and 10

    use crate::routing::typed::{NOT_CHECKED, NO_JOBS_FOUND, THE_PINNED_MESSAGE_IS_FULL};

    /// Sixteen names long enough that the roster and a few requests fill the
    /// board, as the Creator's pinned message of sixteen servers did.
    fn sixteen_names() -> Vec<String> {
        (0..16).map(|at| format!("{at:02}-a-render-box-with-a-longer-name")).collect()
    }

    fn the_holders_roster(fleet: &AFleet) -> Vec<String> {
        let holder = fleet.members.iter().find(|m| m.alive && m.listener.is_holding()).expect("one machine holds");
        holder.listener.the_board_as_last_read().map(|b| b.roster.iter().map(|r| r.machine.clone()).collect()).unwrap_or_default()
    }

    /// What the bot said, leaving out the filler's own notice: an action to
    /// a machine that never existed is, rightly, never confirmed.
    fn said_but_the_filler(fleet: &AFleet) -> Vec<(i64, String)> {
        fleet.sim.said_to_the_user().into_iter().filter(|(_, t)| !t.contains("An action was not confirmed")).collect()
    }

    fn the_refusals(fleet: &AFleet) -> usize {
        fleet.sim.said_to_the_user().iter().filter(|(_, t)| t.contains("not accepted")).count()
    }

    /// **Note 8, Sol's (a) and (b), and note 10's first row: sixteen
    /// remembered servers, fourteen of them gone, the two live ones the holder
    /// and the last listed.** Every server is asked, in groups the board holds;
    /// one reply, no refusal per request; the gone ones named once and then
    /// off the roster; a second `/status` names only the two; `/frame` after
    /// it says there is no job rather than refusing. **Failed before the
    /// fix**: every request was boarded at once, the ones that did not fit
    /// each drew *“/status” not accepted*, and their servers read *Did not
    /// answer.* though never asked.
    #[test]
    fn notes_8_sixteen_remembered_servers_fourteen_gone_are_all_asked_and_answered_in_one_reply() {
        let names = sixteen_names();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let (mut fleet, holder) = AFleet::settled(&refs);
        let roster = the_holders_roster(&fleet);
        assert_eq!(roster.len(), 16);
        let last = roster.last().unwrap().trim_start_matches("machine-").to_string();
        assert_ne!(last, holder);
        for member in fleet.members.iter_mut() {
            member.alive = member.name == holder || member.name == last;
        }
        for _ in 0..5 {
            fleet.a_round();
        }
        let upper = |name: &str| format!("Server {}", name.to_uppercase());
        fleet.sim.the_user_types(CHAT, "/status");
        fleet
            .rounds_until(300, |f| f.sim.said_to_the_user().iter().any(|(_, t)| t.contains(&format!("{}\nIdle.", upper(&last)))))
            .unwrap_or_else(|| panic!("the reply: {:?}", fleet.sim.said_to_the_user()));
        for _ in 0..20 {
            fleet.a_round();
        }
        let said: Vec<String> = fleet.sim.said_to_the_user().into_iter().map(|(_, t)| t).collect();
        assert_eq!(the_refusals(&fleet), 0, "no refusal per request: {said:?}");
        let whole = said.join("\n");
        for name in names.iter().filter(|n| **n != holder && **n != last) {
            assert_eq!(whole.matches(&format!("{}\nDid not answer.", upper(name))).count(), 1, "{name} named once: {said:?}");
        }
        assert!(whole.contains(&format!("{}\nIdle.", upper(&holder))), "{said:?}");
        assert!(!whole.contains(NOT_CHECKED), "every server was asked: {said:?}");
        let mut left = the_holders_roster(&fleet);
        left.sort();
        let mut live = vec![the_machine(&holder), the_machine(&last)];
        live.sort();
        assert_eq!(left, live, "the gone servers are off the roster");

        // The second `/status`: the two, nothing else.
        let before = said.len();
        fleet.sim.the_user_types(CHAT, "/status");
        fleet.rounds_until(60, |f| f.sim.said_to_the_user().len() > before).expect("the second reply");
        for _ in 0..10 {
            fleet.a_round();
        }
        let said = fleet.sim.said_to_the_user();
        assert_eq!(said.len(), before + 1, "{said:?}");
        assert!(!said[before].1.contains("Did not answer."), "{}", said[before].1);
        // And `/frame`: no job, said so.
        fleet.sim.the_user_types(CHAT, "/frame");
        fleet.rounds_until(60, |f| f.said(NO_JOB_TO_SEND_A_FRAME_FROM) == 1).unwrap_or_else(|| panic!("{:?}", fleet.sim.said_to_the_user()));
        assert_eq!(the_refusals(&fleet), 0);
    }

    /// Fills the holder's board with one action to a gone machine, leaving
    /// room for `requests` state requests of this fleet and no more — **and,
    /// where any, for the command's own record** (R10 as added 2026-11-13),
    /// which a command writes on the board before its requests.
    fn fill_the_board_leaving_room_for(fleet: &mut AFleet, holder: &str, requests: usize) {
        let mut board = fleet.member(holder).listener.the_board_as_last_read().unwrap();
        if requests > 0 {
            let request = crate::routing::gather::a_state_request("ask-99999", "", crate::routing::gather::WhatAGatherIsFor::HowIsItGoing, 99999);
            board.commands.push(crate::board::text::ACommandUnderWay { gather: "ask-99999".into(), update: 99999, action: request.action, payload: request.payload });
        }
        let filler = crate::listener::an_action_for("gone", "filler", json!("")).unwrap();
        fill_the_board_with(fleet, holder, requests, board, filler);
    }

    /// The same, with the filler given: `board` is what is measured against.
    fn fill_the_board_with(fleet: &mut AFleet, holder: &str, requests: usize, board: TheBoard, mut filler: AnEntry) {
        let longest = board.roster.iter().map(|r| r.machine.clone()).max_by_key(|m| m.len()).unwrap();
        let fits = |filler: &AnEntry, n: usize| {
            let AnAdmission::Accepted(mut with) = admit(&board, filler, "t+99999") else { return false };
            for at in 0..n {
                // A run's request, its identity as long as the routing's own
                // (R10 as changed 2026-11-13, Sol's second check, point 2).
                let request = crate::routing::gather::a_state_request_in_a_run("ask-99999", "abcdef", &format!("{longest}{at}"), crate::routing::gather::WhatAGatherIsFor::HowIsItGoing, 99999);
                match admit(&with, &request, "t+99999") {
                    AnAdmission::Accepted(next) => with = next,
                    _ => return false,
                }
            }
            true
        };
        let mut size = 0;
        loop {
            filler.payload = json!("x".repeat(size + 10));
            if !fits(&filler, requests) {
                break;
            }
            size += 10;
        }
        filler.payload = json!("x".repeat(size));
        assert!(fits(&filler, requests) && size > 0);
        let operation = filler.operation.clone();
        fleet.member(holder).listener.propose(filler);
        fleet
            .rounds_until(5, |f| f.members.iter().any(|m| m.listener.is_holding() && m.listener.the_board_as_last_read().is_some_and(|b| b.instructions.iter().any(|e| e.operation == operation))))
            .expect("the filler was admitted");
    }

    /// **Note 10, the second row: a full board refusing every request.** The
    /// command ends once, each server *Not checked.*, the reason said once,
    /// the update confirmed and the next one heard; no server is taken off.
    /// **Failed before the fix**: a refusal per request, and no reply at all,
    /// since a gather none of whose entries reached the board was never
    /// composed.
    #[test]
    fn notes_10_a_board_that_admits_no_request_ends_the_command_once_and_names_every_server_not_checked() {
        let names = ["a", "b", "c"];
        let (mut fleet, holder) = AFleet::settled(&names);
        fill_the_board_leaving_room_for(&mut fleet, &holder, 0);
        let typed = fleet.sim.the_user_types(CHAT, "/status");
        fleet.rounds_until(30, |f| f.sim.said_to_the_user().iter().any(|(_, t)| t.contains(NOT_CHECKED))).unwrap_or_else(|| panic!("{:?}", fleet.sim.said_to_the_user()));
        for _ in 0..10 {
            fleet.a_round();
        }
        let said = said_but_the_filler(&fleet);
        assert_eq!(said.len(), 1, "one answer: {said:?}");
        for name in names {
            assert!(said[0].1.contains(&format!("Server {}\n{NOT_CHECKED}", name.to_uppercase())), "{said:?}");
        }
        assert!(said[0].1.ends_with(THE_PINNED_MESSAGE_IS_FULL), "{said:?}");
        assert!(fleet.sim.state().confirmed_below > typed, "the update was confirmed");
        assert_eq!(the_holders_roster(&fleet).len(), 3, "a server never asked is not taken off");
        fleet.sim.the_user_types(CHAT, "hello");
        fleet.rounds_until(10, |f| f.said(NOT_A_REQUEST) == 1).expect("a later update is still heard");
        // `/frame` the same: never *No jobs on your servers.*
        fleet.sim.the_user_types(CHAT, "/frame");
        fleet.rounds_until(30, |f| f.sim.said_to_the_user().iter().any(|(_, t)| t.starts_with(NO_JOBS_FOUND))).unwrap_or_else(|| panic!("{:?}", fleet.sim.said_to_the_user()));
        assert_eq!(fleet.said(NO_JOB_TO_SEND_A_FRAME_FROM), 0);
        assert_eq!(the_refusals(&fleet), 0, "{:?}", fleet.sim.said_to_the_user());
        // **A reply the board cannot hold names its own command**, never *an
        // action* (found while writing note 10's fourth row).
        let unknown = fleet.sim.a_message_from_the_bot("a message nobody registered");
        fleet.sim.the_user_replies_with(unknown, "/stop", None);
        fleet
            .rounds_until(30, |f| f.sim.said_to_the_user().iter().any(|(_, t)| t.contains("\u{201c}/stop\u{201d} not accepted")))
            .unwrap_or_else(|| panic!("{:?}", fleet.sim.said_to_the_user()));
    }

    /// **Note 10, the second row's other half: a board with room for one
    /// request at a time asks every server in turn**, and one reply names all
    /// three as they are. **Failed before the fix**: two refusals, and two
    /// servers *Did not answer.* though alive.
    #[test]
    fn notes_10_a_board_with_room_for_one_request_asks_every_server_in_turn() {
        let names = ["a", "b", "c"];
        let (mut fleet, holder) = AFleet::settled(&names);
        for name in the_others(&holder, &names) {
            *lock(&fleet.member(&name).jobs.0) = vec![a_rendering_job(&name, "1")];
        }
        fill_the_board_leaving_room_for(&mut fleet, &holder, 1);
        fleet.sim.the_user_types(CHAT, "/status");
        fleet.rounds_until(80, |f| !f.sim.said_to_the_user().is_empty()).expect("answered");
        for _ in 0..10 {
            fleet.a_round();
        }
        let said = said_but_the_filler(&fleet);
        assert_eq!(said.len(), 1, "{said:?}");
        assert_eq!(said[0].1.matches("· frame 12 of 40 · 30%").count(), 2, "{said:?}");
        assert!(!said[0].1.contains("Did not answer.") && !said[0].1.contains(NOT_CHECKED), "{said:?}");
    }

    /// **Note 10, the eighth row: `/frame` with no server answering is not
    /// `/frame` with servers answering and no job.** **Failed before the
    /// fix**: both said *No jobs on your servers.*
    #[test]
    fn notes_10_frame_with_a_server_silent_says_no_jobs_found_and_names_it() {
        let names = ["a", "b"];
        let (mut fleet, holder) = AFleet::settled(&names);
        fleet.sim.the_user_types(CHAT, "/frame");
        fleet.rounds_until(30, |f| f.said(NO_JOB_TO_SEND_A_FRAME_FROM) == 1).expect("all answered: no jobs");
        let other = the_others(&holder, &names).remove(0);
        fleet.member(&other).alive = false;
        fleet.sim.the_user_types(CHAT, "/frame");
        let expected = format!("{NO_JOBS_FOUND}\nServer {} did not answer.", other.to_uppercase());
        fleet.rounds_until(30, |f| f.said(&expected) == 1).unwrap_or_else(|| panic!("{:?}", fleet.sim.said_to_the_user()));
        assert_eq!(fleet.said(NO_JOB_TO_SEND_A_FRAME_FROM), 1);
    }


    /// **Note 8's last ask, B14's roll call: a roster of gone servers clears
    /// itself with no step from the user.** Four servers settle; two that do
    /// not hold are destroyed, and then the holder stops too. The server left
    /// takes the slot over a board still listing all four; nobody types
    /// anything. Within a few minutes the roster lists that server alone, and
    /// nothing was said in the chat. **Failed before the roll call**: the
    /// roster kept all four for as long as nobody asked anything.
    #[test]
    fn notes_8_a_roster_of_gone_servers_clears_itself_once_a_holder_starts_and_nothing_is_said() {
        let names = ["a", "b", "c", "d"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let others = the_others(&holder, &names);
        let survivor = others[0].clone();
        for gone in &others[1..] {
            fleet.member(gone).alive = false;
        }
        fleet.member(&holder).alive = false;
        fleet.rounds_until(200, |f| f.holder().as_deref() == Some(survivor.as_str())).expect("the survivor holds");
        assert_eq!(the_holders_roster(&fleet).len(), 4, "the successor copied the roster (B3)");
        fleet
            .rounds_until(200, |f| the_holders_roster(f) == vec![the_machine(&survivor)])
            .unwrap_or_else(|| panic!("the roster: {:?}", the_holders_roster(&fleet)));
        assert!(fleet.sim.said_to_the_user().is_empty(), "nothing said: {:?}", fleet.sim.said_to_the_user());
    }

    /// **The roll call at rest**: a holder that has heard from every server
    /// since it began asks none of them, and nothing is said. *(Narrowed
    /// 2026-11-13, Sol's look at the Telegram fixes: this checks the roster
    /// and the chat only. A live server slow to answer is
    /// `sol_5_a_slow_live_server_that_misses_the_roll_call_stays_listed`'s.)*
    #[test]
    fn notes_8_the_roll_call_keeps_every_live_server() {
        let names = ["a", "b", "c"];
        let (mut fleet, _) = AFleet::settled(&names);
        for _ in 0..200 {
            fleet.a_round();
        }
        assert_eq!(the_holders_roster(&fleet).len(), 3);
        assert!(fleet.sim.said_to_the_user().is_empty(), "{:?}", fleet.sim.said_to_the_user());
    }

    /// **Note 8: a server removed in the app leaves the pinned message.**
    /// Its role switched off, a server that does not hold pins one last
    /// machinery message asking to be taken off, and stops; the holder takes
    /// it off, and the next `/status` does not name it. **Failed before the
    /// fix**: nothing took it off, and the next `/status` said it *Did not
    /// answer.*
    #[test]
    fn notes_8_a_server_whose_role_is_switched_off_leaves_the_roster() {
        let names = ["a", "b", "c"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let removed = the_others(&holder, &names).remove(0);
        assert!(fleet.member(&removed).listener.say_it_is_leaving(), "the last message was sent");
        fleet.member(&removed).alive = false;
        fleet
            .rounds_until(20, |f| !the_holders_roster(f).contains(&the_machine(&removed)))
            .unwrap_or_else(|| panic!("the roster: {:?}", the_holders_roster(&fleet)));
        fleet.sim.the_user_types(CHAT, "/status");
        fleet.rounds_until(30, |f| !f.sim.said_to_the_user().is_empty()).expect("the reply");
        let said = fleet.sim.said_to_the_user();
        assert!(!said[0].1.contains(&format!("Server {}", removed.to_uppercase())), "{said:?}");
        assert!(!said[0].1.contains("Did not answer."), "{said:?}");
        assert!(!fleet.member(&holder).listener.say_it_is_leaving(), "a holder takes itself off by its own last edit");
    }


    /// A message from the bot, registered on `name` as about `about`.
    fn a_message_registered_on(fleet: &mut AFleet, name: &str, about: WhatAMessageIsAbout) -> i64 {
        let message = fleet.sim.a_message_from_the_bot(&format!("a message of {name}"));
        let line = ASentMessage { message, conversation: CHAT, about };
        fleet.member(name).store.register_a_sent_message(line).unwrap();
        message
    }

    fn about_the_job_of(name: &str) -> WhatAMessageIsAbout {
        WhatAMessageIsAbout::AJob { job: format!("job-{name}"), generation: Some("1".into()), frame: None, layer: None }
    }

    /// **Note 10, the fourth row: a reply to a dead server's own saved
    /// message, after another server has taken the slot, on a board nearly
    /// full.** `/frame` falls back to the one live job; `/stop` and
    /// `/reporting` change nothing and say why; nothing is refused for room.
    #[test]
    fn notes_10_a_reply_to_a_dead_servers_message_after_a_hand_over_on_a_nearly_full_board() {
        let names = ["a", "b", "c"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let others = the_others(&holder, &names);
        let live = others[0].clone();
        *lock(&fleet.member(&live).jobs.0) = vec![a_rendering_job(&live, "1")];
        let message = a_message_registered_on(&mut fleet, &holder, about_the_job_of(&holder));
        fleet.member(&holder).alive = false;
        fleet.rounds_until(200, |f| f.holder().is_some()).expect("another server holds");
        let new_holder = fleet.holder().unwrap();
        fill_the_board_leaving_room_for(&mut fleet, &new_holder, 2);
        fleet.sim.the_user_replies_with(message, "/stop", None);
        fleet.rounds_until(60, |f| f.said(COULD_NOT_TELL_WHICH_JOB) == 1).unwrap_or_else(|| panic!("{:?}", fleet.sim.said_to_the_user()));
        fleet.sim.the_user_replies_with(message, "/reporting 10", None);
        fleet.rounds_until(60, |f| f.said(COULD_NOT_TELL_WHICH_JOB) == 2).unwrap_or_else(|| panic!("{:?}", fleet.sim.said_to_the_user()));
        assert!(the_acted(&fleet).is_empty(), "{:?}", the_acted(&fleet));
        fleet.sim.the_user_replies_with(message, "/frame", None);
        fleet.rounds_until(120, |f| !lock(&f.acted).is_empty()).unwrap_or_else(|| panic!("{:?}", fleet.sim.said_to_the_user()));
        let (owner, entry) = the_acted(&fleet)[0].clone();
        assert_eq!((owner, entry.action.as_str()), (live.clone(), SENDING_THE_NEWEST_FRAME));
        assert_eq!(the_refusals(&fleet), 0, "{:?}", fleet.sim.said_to_the_user());
    }

    /// **Note 10, the fifth row: a reply to the bot's own general answer,
    /// sent by a server that has since stopped listening, is as no reply.**
    /// **Failed before the fix**: the line was its sender's alone, nobody
    /// claimed the reply, and `/stop` answered *Could not tell which job*.
    #[test]
    fn notes_10_a_reply_to_a_general_answer_from_a_server_no_longer_listening_is_as_no_reply() {
        let names = ["a", "b"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let other = the_others(&holder, &names).remove(0);
        fleet.sim.the_user_types(CHAT, "/stop");
        fleet.rounds_until(30, |f| f.said(NOTHING_TO_STOP) == 1).expect("answered");
        let answer = fleet.sim.said_to_the_user().iter().rev().find(|(_, t)| t == NOTHING_TO_STOP).unwrap().0;
        // The listener stops listening and starts again behind the other.
        fleet.member(&holder).alive = false;
        fleet.rounds_until(200, |f| f.holder().as_deref() == Some(other.as_str())).expect("the other holds");
        fleet.member(&holder).alive = true;
        fleet.rounds_until(200, |f| f.holder().is_some() && the_holders_roster(f).contains(&the_machine(&holder))).expect("one holds, both listed");
        *lock(&fleet.member(&holder).jobs.0) = vec![a_rendering_job(&holder, "1")];
        fleet.sim.the_user_replies_with(answer, "/stop", None);
        fleet
            .rounds_until(60, |f| lock(&f.acted).iter().any(|(_, e)| e.action == crate::job_messages::ASK_TO_STOP_THIS_JOB))
            .unwrap_or_else(|| panic!("{:?} {:?}", fleet.sim.said_to_the_user(), the_acted(&fleet)));
        let stops: Vec<(String, AnEntry)> = the_acted(&fleet).into_iter().filter(|(_, e)| e.action == crate::job_messages::ASK_TO_STOP_THIS_JOB).collect();
        assert_eq!(stops.len(), 1, "{:?}", the_acted(&fleet));
        assert_eq!(stops[0].0, holder);
        for _ in 0..10 {
            fleet.a_round();
        }
        assert_eq!(fleet.said(COULD_NOT_TELL_WHICH_JOB), 0, "{:?}", fleet.sim.said_to_the_user());
    }

    /// **Note 10, the sixth row: a reply to an idle server's status message
    /// is as no reply.** **Failed before the fix**: the status message showed
    /// no job, so the reply resolved to nothing and `/stop` answered *Could
    /// not tell which job*.
    #[test]
    fn notes_10_a_reply_to_an_idle_servers_status_message_is_as_no_reply() {
        let names = ["a", "b"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let idle = the_others(&holder, &names).remove(0);
        *lock(&fleet.member(&holder).jobs.0) = vec![a_rendering_job(&holder, "1")];
        let status = fleet.sim.a_message_from_the_bot("Server idle status");
        fleet.member(&idle).store.record_the_status_message(status).unwrap();
        fleet.sim.the_user_replies_with(status, "/stop", None);
        fleet
            .rounds_until(60, |f| lock(&f.acted).iter().any(|(_, e)| e.action == crate::job_messages::ASK_TO_STOP_THIS_JOB))
            .unwrap_or_else(|| panic!("{:?} {:?}", fleet.sim.said_to_the_user(), the_acted(&fleet)));
        let stops: Vec<(String, AnEntry)> = the_acted(&fleet).into_iter().filter(|(_, e)| e.action == crate::job_messages::ASK_TO_STOP_THIS_JOB).collect();
        assert_eq!(stops.len(), 1, "{:?}", the_acted(&fleet));
        assert_eq!(stops[0].0, holder, "the one live job, as with no reply");
        for _ in 0..10 {
            fleet.a_round();
        }
        assert_eq!(fleet.said(COULD_NOT_TELL_WHICH_JOB), 0, "{:?}", fleet.sim.said_to_the_user());
    }

    /// **Note 10, the seventh row: answers arriving while the listener
    /// changes, the requests near their deadline.** The holder stops just as
    /// the replies are pinned; the server that takes over sends one result,
    /// and no server whose answer came in is taken off the roster.
    #[test]
    fn notes_10_answers_arriving_while_the_listener_changes_give_one_result_and_take_nobody_off() {
        let names = ["a", "b", "c"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let others = the_others(&holder, &names);
        for name in &others {
            *lock(&fleet.member(name).jobs.0) = vec![a_rendering_job(name, "1")];
        }
        fleet.sim.the_user_types(CHAT, "/status");
        let board_id = fleet.member(&holder).store.the_board().unwrap().unwrap();
        let on_the_board = move |f: &AFleet| {
            let s = f.sim.state();
            matches!(
                what_is_pinned(&json!({ "pinned_message": s.the_pinned_message(board_id) })),
                WhatIsPinned::ABoard { board, .. } if board.instructions.iter().filter(|e| e.kind == AKindOfEntry::StateRequest).count() == 2
            )
        };
        fleet.rounds_until(10, on_the_board).expect("both requests are on the board");
        fleet.member(&holder).alive = false;
        fleet.rounds_until(200, |f| f.holder().is_some()).expect("another holds");
        for _ in 0..40 {
            fleet.a_round();
        }
        let said: Vec<String> = fleet.sim.said_to_the_user().into_iter().map(|(_, t)| t).collect();
        let with_both = said.iter().filter(|t| others.iter().all(|o| t.contains(&format!("Server {}\nJob {}", o.to_uppercase(), o.to_uppercase())))).count();
        // **Sol's look at the Telegram fixes: exactly one result, never none**
        // (R10 as changed 2026-11-13: the next holder runs the command from
        // its record). Until then this allowed no answer at all.
        assert_eq!(said.len(), 1, "exactly one result: {said:?}");
        assert_eq!(with_both, 1, "the result names both answers: {said:?}");
        let roster = the_holders_roster(&fleet);
        for name in &others {
            assert!(roster.contains(&the_machine(name)), "{name} answered and stays: {roster:?}");
        }
    }

    /// **Note 10, the last row: a reply to a message whose register line left
    /// with the 2,000-line bound** takes the full path: `/frame` falls back to
    /// the one live job, `/stop` changes nothing and says why.
    #[test]
    fn notes_10_a_reply_to_a_message_the_register_has_let_go_takes_the_full_path() {
        let names = ["a", "b"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let owner = the_others(&holder, &names).remove(0);
        *lock(&fleet.member(&owner).jobs.0) = vec![a_rendering_job(&owner, "1")];
        let old = a_message_registered_on(&mut fleet, &owner, about_the_job_of(&owner));
        for at in 0..crate::worker_state::THE_MOST_LINES_THE_REGISTER_HOLDS {
            let line = ASentMessage { message: 1_000_000 + at as i64, conversation: CHAT, about: about_the_job_of(&owner) };
            fleet.member(&owner).store.register_a_sent_message(line).unwrap();
        }
        assert!(fleet.member(&owner).store.the_sent_message(old).unwrap().is_none(), "the oldest line has left");
        fleet.sim.the_user_replies_with(old, "/stop", None);
        fleet.rounds_until(60, |f| f.said(COULD_NOT_TELL_WHICH_JOB) == 1).unwrap_or_else(|| panic!("{:?}", fleet.sim.said_to_the_user()));
        assert!(the_acted(&fleet).is_empty());
        fleet.sim.the_user_replies_with(old, "/frame", None);
        fleet.rounds_until(60, |f| !lock(&f.acted).is_empty()).unwrap_or_else(|| panic!("{:?}", fleet.sim.said_to_the_user()));
        assert_eq!(the_acted(&fleet)[0].1.action, SENDING_THE_NEWEST_FRAME);
    }

    // ------------------------------------------------------------ Sol's look at the Telegram fixes, 2026-11-13

    /// Who sent a message to the user saying exactly `text`.
    fn who_said(fleet: &AFleet, text: &str) -> Vec<String> {
        fleet
            .sim
            .state()
            .heard
            .iter()
            .filter(|(_, method, fields)| method == "sendMessage" && fields["text"].as_str() == Some(text))
            .map(|(caller, _, _)| caller.clone())
            .collect()
    }

    /// **Sol's point 1: one command gets exactly one complete answer through a
    /// hand-over, from the listener that holds at the end.** Four servers on a
    /// board with room for one request at a time, so the command is still
    /// asking in groups when its listener goes quiet; one server is slow
    /// across the hand-over, so its reply reaches the next listener late; and
    /// the old listener comes back and lives on beside it. **Failed before
    /// the fix**: the groups still to ask and the answers taken in lived only
    /// in the old listener, so the new one composed what it saw leave of the
    /// command — a partial answer — or nothing.
    #[test]
    fn sol_1_a_hand_over_mid_command_gives_exactly_one_complete_answer() {
        let names = ["a", "b", "c", "d"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let others = the_others(&holder, &names);
        for name in &names {
            *lock(&fleet.member(name).jobs.0) = vec![a_rendering_job(name, "1")];
        }
        fill_the_board_leaving_room_for(&mut fleet, &holder, 1);
        fleet.sim.the_user_types(CHAT, "/status");
        // The first group asks one server; the holder's own answer is in.
        let board_of = |f: &AFleet, name: &str| f.members.iter().find(|m| m.name == name).and_then(|m| m.listener.the_board_as_last_read());
        let asking = |f: &AFleet| -> Option<String> {
            let board = board_of(f, &holder)?;
            board.instructions.iter().find(|e| e.kind == AKindOfEntry::StateRequest).and_then(|e| match &e.addressee {
                crate::board::instructions::TheAddressee::Machine(m) => Some(m.trim_start_matches("machine-").to_string()),
                _ => None,
            })
        };
        fleet.rounds_until(20, |f| asking(f).is_some_and(|m| m != holder)).expect("a group is being asked");
        let slow = asking(&fleet).unwrap();
        // The listener goes quiet, and so does the server being asked.
        fleet.member(&holder).alive = false;
        fleet.member(&slow).alive = false;
        fleet.rounds_until(200, |f| f.holder().is_some()).expect("another server holds");
        let next = fleet.holder().unwrap();
        assert!(others.contains(&next) && next != slow);
        // The old listener lives on beside the new; the slow one answers late.
        fleet.member(&holder).alive = true;
        fleet.member(&slow).alive = true;
        let complete = |text: &str| names.iter().all(|n| text.contains(&format!("Server {}\nJob {}", n.to_uppercase(), n.to_uppercase())));
        fleet
            .rounds_until(300, |f| said_but_the_filler(f).iter().any(|(_, t)| complete(t)))
            .unwrap_or_else(|| panic!("a complete answer: {:?}", said_but_the_filler(&fleet)));
        for _ in 0..60 {
            fleet.a_round();
        }
        let answers: Vec<String> = said_but_the_filler(&fleet).into_iter().map(|(_, t)| t).filter(|t| t.starts_with("Server ")).collect();
        assert_eq!(answers.len(), 1, "exactly one answer: {answers:?}");
        assert!(complete(&answers[0]) && !answers[0].contains("Did not answer.") && !answers[0].contains(NOT_CHECKED), "{answers:?}");
        let holder_now = fleet.holder().unwrap();
        assert_eq!(who_said(&fleet, &answers[0]), vec![holder_now], "sent by the listener");
        assert!(fleet.sim.the_board_on_top().is_some_and(|b| b.commands.is_empty()), "the command is off the board once answered");
    }

    /// **Sol's point 2: `/reporting 10` sent as a reply to a general answer
    /// another server sent while it listened** is handled by the listener as
    /// if typed with no reply, and so is a tap on that server's old ask:
    /// every server is told, and one reply says so. **Failed before the
    /// fix**: the old listener started the round on itself, the answers went
    /// to the new listener, which had no record of the choice, and nothing
    /// was told or said.
    #[test]
    fn sol_2_a_reply_and_a_tap_on_another_servers_general_message_reach_every_server() {
        let names = ["a", "b"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let other = the_others(&holder, &names).remove(0);
        fleet.sim.the_user_types(CHAT, "/stop");
        fleet.rounds_until(30, |f| f.said(NOTHING_TO_STOP) == 1).expect("answered");
        let answer = fleet.sim.said_to_the_user().iter().rev().find(|(_, t)| t == NOTHING_TO_STOP).unwrap().0;
        fleet.sim.the_user_types(CHAT, "/reporting");
        let ask = format!("{}\n{}", crate::routing::THE_PHONES_ASK, crate::routing::FOR_OTHER_MINUTES);
        fleet.rounds_until(20, |f| f.said(&ask) == 1 && !the_buttons_under(f, &ask).1.is_empty()).expect("the ask");
        let (message, buttons) = the_buttons_under(&fleet, &ask);
        // The listener stops listening and starts again behind the other.
        fleet.member(&holder).alive = false;
        fleet.rounds_until(200, |f| f.holder().as_deref() == Some(other.as_str())).expect("the other holds");
        fleet.member(&holder).alive = true;
        fleet.rounds_until(200, |f| f.holder().is_some() && the_holders_roster(f).contains(&the_machine(&holder))).expect("one holds, both listed");
        fleet.sim.the_user_replies_with(answer, "/reporting 10", None);
        let set = "Reporting set to \u{201c}A picture every 10 minutes\u{201d} for every job and new jobs.";
        fleet.rounds_until(80, |f| f.said(set) == 1).unwrap_or_else(|| panic!("the reply: {:?}", fleet.sim.said_to_the_user()));
        let told = |f: &AFleet, value: Value| {
            let mut machines: Vec<String> = the_acted(f).into_iter().filter(|(_, e)| e.action == EVERY_LIVE_JOBS_REPORTING && e.payload["value"] == value).map(|(m, _)| m).collect();
            machines.sort();
            machines
        };
        let mut both = vec![holder.clone(), other.clone()];
        both.sort();
        assert_eq!(told(&fleet, json!({ "APictureEveryFewMinutes": { "minutes": 10 } })), both, "{:?}", the_acted(&fleet));
        // The tap on the old listener's ask, too.
        fleet.sim.the_user_taps(CHAT, message, &buttons[3].1);
        let alerts = "Reporting set to \u{201c}Alerts only\u{201d} for every job and new jobs.";
        fleet.rounds_until(80, |f| f.said(alerts) == 1).unwrap_or_else(|| panic!("the tap's reply: {:?}", fleet.sim.said_to_the_user()));
        assert_eq!(told(&fleet, json!("OnlyWhatNeedsAnAnswer")), both, "{:?}", the_acted(&fleet));
        for _ in 0..20 {
            fleet.a_round();
        }
        assert_eq!(fleet.said(set), 1);
        assert_eq!(fleet.said(alerts), 1);
        assert_eq!(fleet.said(COULD_NOT_TELL_WHICH_JOB), 0, "{:?}", fleet.sim.said_to_the_user());
    }

    /// Thirty finished jobs with long names, as a server that has rendered a
    /// season of shots holds them.
    fn a_season_of_finished_jobs(name: &str) -> Vec<AJobAsHeld> {
        (0..30)
            .map(|at| AJobAsHeld {
                job: format!("job-{name}-{at:02}"),
                label: format!("kitchen_v{at:02}_final_lighting_pass_with_the_long_name"),
                generation: "1".into(),
                record_directory: true,
                rendering: None,
                waiting: None,
            })
            .collect()
    }

    /// **Sol's point 3: two `/frame` requests read together by a slow server
    /// are both answered**, its replies said in turn. Each reply carries half
    /// a machinery message of finished jobs, so the two together pass the
    /// bound. **Failed before the fix**: nothing at all was said, both
    /// requests expired, the live server was named as not answering twice and
    /// taken off.
    #[test]
    fn sol_3_two_frame_requests_read_together_are_both_answered() {
        let names = ["a", "b"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let slow = the_others(&holder, &names).remove(0);
        *lock(&fleet.member(&slow).jobs.0) = a_season_of_finished_jobs(&slow);
        fleet.member(&slow).alive = false;
        fleet.sim.the_user_types(CHAT, "/frame");
        fleet.sim.the_user_types(CHAT, "/frame");
        let both_standing = |f: &AFleet| {
            f.members.iter().find(|m| m.alive && m.listener.is_holding()).and_then(|m| m.listener.the_board_as_last_read()).is_some_and(|b| {
                b.instructions.iter().filter(|e| e.kind == AKindOfEntry::StateRequest && e.addressee == crate::board::instructions::TheAddressee::Machine(the_machine(&slow))).count() == 2
            })
        };
        fleet.rounds_until(10, both_standing).expect("both requests stand for the slow server");
        fleet.member(&slow).alive = true;
        fleet
            .rounds_until(30, |f| f.sim.said_to_the_user().iter().filter(|(_, t)| t.starts_with(WHICH_JOB)).count() == 2)
            .unwrap_or_else(|| panic!("both answered: {:?}", fleet.sim.said_to_the_user()));
        assert!(!fleet.sim.said_to_the_user().iter().any(|(_, t)| t.contains("did not answer")), "{:?}", fleet.sim.said_to_the_user());
        assert!(the_holders_roster(&fleet).contains(&the_machine(&slow)), "the live server stays");
    }

    /// The fleet of the roll call's own tests: four servers settle, the
    /// holder and `gone` stop, and the survivor that takes over holds a board
    /// still listing all four. Gives back the survivor.
    fn a_successor_over_a_remembered_roster(fleet: &mut AFleet, holder: &str, names: &[&str], quiet: &[String]) -> String {
        let others = the_others(holder, names);
        let survivor = others.iter().find(|o| !quiet.contains(o)).unwrap().clone();
        for name in quiet {
            fleet.member(name).alive = false;
        }
        fleet.member(holder).alive = false;
        fleet.rounds_until(200, |f| f.holder().as_deref() == Some(survivor.as_str())).expect("the survivor holds");
        assert_eq!(the_holders_roster(fleet).len(), 4, "the successor copied the roster (B3)");
        survivor
    }

    /// **Sol's point 4: a roll call that finds the board full is not used
    /// up** — it asks again when there is room, and the gone servers still
    /// leave; and its name carries its holder. The board is full from the
    /// moment the survivor holds until an entry with a long deadline leaves.
    /// **Failed before the fix**: the roll call ended at its first refusal
    /// and the four stayed listed for good; and its name was the time the
    /// computer had held, which another computer could repeat.
    #[test]
    fn sol_4_a_roll_call_on_a_full_board_asks_again_when_there_is_room() {
        let names = ["a", "b", "c", "d"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let gone: Vec<String> = the_others(&holder, &names).into_iter().skip(1).collect();
        let survivor = a_successor_over_a_remembered_roster(&mut fleet, &holder, &names, &gone);
        let board = fleet.member(&survivor).listener.the_board_as_last_read().unwrap();
        let mut filler = crate::routing::gather::a_state_request("filler", "machine-never", crate::routing::gather::WhatAGatherIsFor::HowIsItGoing, 1);
        filler.deadline_seconds = 150;
        fill_the_board_with(&mut fleet, &survivor, 0, board, filler);
        let roll = |f: &AFleet| {
            f.members.iter().find(|m| m.alive && m.listener.is_holding()).and_then(|m| m.listener.the_board_as_last_read()).and_then(|b| {
                b.instructions.iter().find(|e| e.payload.get("purpose").and_then(Value::as_str) == Some("the roll call")).map(|e| e.payload["gather"].as_str().unwrap_or_default().to_string())
            })
        };
        fleet.rounds_until(250, |f| roll(f).is_some()).unwrap_or_else(|| panic!("the roll call asks once there is room: {:?} {:?}", the_holders_roster(&fleet), fleet.member(&survivor).listener.the_board_as_last_read().map(|b| b.instructions.iter().map(|e| (e.operation.clone(), e.deadline_seconds)).collect::<Vec<_>>())));
        let name = roll(&fleet).unwrap();
        assert!(name.contains(&format!("machine{survivor}")), "named by its holder: {name}");
        fleet
            .rounds_until(200, |f| the_holders_roster(f) == vec![the_machine(&survivor)])
            .unwrap_or_else(|| panic!("the roster: {:?}", the_holders_roster(&fleet)));
        assert!(fleet.sim.said_to_the_user().iter().all(|(_, t)| t.contains("An action was not confirmed")), "nothing said: {:?}", fleet.sim.said_to_the_user());
    }

    /// **Sol's point 5: a live server that misses the roll call's first ask
    /// is asked again and stays listed.** It was quiet across the hand-over,
    /// so the roll call asks it; it misses the first ask and is back for the
    /// second. **Failed before the fix**: it was taken off the roster at the
    /// first miss (and put itself back later, at the cost of a pin).
    #[test]
    fn sol_5_a_slow_live_server_that_misses_the_roll_call_stays_listed() {
        let names = ["a", "b", "c", "d"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let others = the_others(&holder, &names);
        let slow = others[2].clone();
        let gone = vec![others[1].clone(), slow.clone()];
        let survivor = a_successor_over_a_remembered_roster(&mut fleet, &holder, &names, &gone);
        let listed = |f: &AFleet| the_holders_roster(f).contains(&the_machine(&slow));
        let asked_again = |f: &AFleet| {
            f.members.iter().find(|m| m.name == survivor).and_then(|m| m.listener.the_board_as_last_read()).is_some_and(|b| {
                b.instructions.iter().any(|e| e.operation.ends_with("-again") && e.addressee == crate::board::instructions::TheAddressee::Machine(the_machine(&slow)))
            })
        };
        fleet.rounds_until(200, |f| asked_again(f) || !listed(f)).expect("the roll call reached the slow server");
        assert!(listed(&fleet), "not taken off at the first miss: {:?}", the_holders_roster(&fleet));
        fleet.member(&slow).alive = true;
        for _ in 0..40 {
            fleet.a_round();
            assert!(listed(&fleet), "the slow server stays listed: {:?}", the_holders_roster(&fleet));
        }
        let mut left = the_holders_roster(&fleet);
        left.sort();
        let mut live = vec![the_machine(&survivor), the_machine(&slow)];
        live.sort();
        assert_eq!(left, live, "the gone one is off");
    }

    // ------------------------------------------------------------ Sol's second check of the Telegram fixes, 2026-11-13

    /// The answers to a command that start with a server's line, as `/status`
    /// composes them.
    fn the_status_answers(fleet: &AFleet) -> Vec<String> {
        said_but_the_filler(fleet).into_iter().map(|(_, t)| t).filter(|t| t.starts_with("Server ")).collect()
    }

    /// Whether `name` holds, its board carries a command and no request, and
    /// nothing has been said: every answer is in and none is composed yet.
    fn every_answer_is_in_and_none_sent(fleet: &AFleet, name: &str) -> bool {
        let Some(member) = fleet.members.iter().find(|m| m.name == name && m.listener.is_holding()) else { return false };
        let Some(board) = member.listener.the_board_as_last_read() else { return false };
        !board.commands.is_empty()
            && !board.instructions.iter().any(|e| e.kind == AKindOfEntry::StateRequest)
            && the_status_answers(fleet).is_empty()
    }

    /// **Sol's second check, point 1: a listener paused after its last answer
    /// came in, and resumed after another server has taken over, sends
    /// nothing.** The new listener runs the command from its record and sends
    /// the one answer. **Failed before the fix**: the old listener still
    /// believed it held, composed and sent its answer before it read the
    /// board, and the new one answered too.
    #[test]
    fn sol_second_1_a_listener_paused_after_its_answers_came_in_sends_nothing_once_another_holds() {
        let names = ["a", "b", "c"];
        let (mut fleet, holder) = AFleet::settled(&names);
        for name in &names {
            *lock(&fleet.member(name).jobs.0) = vec![a_rendering_job(name, "1")];
        }
        fleet.sim.the_user_types(CHAT, "/status");
        fleet
            .rounds_until(30, |f| every_answer_is_in_and_none_sent(f, &holder))
            .unwrap_or_else(|| panic!("every answer in, none sent: {:?}", fleet.sim.said_to_the_user()));
        // The listener pauses, another takes over, and the old one resumes.
        fleet.member(&holder).alive = false;
        fleet.rounds_until(200, |f| f.holder().is_some()).expect("another server holds");
        let next = fleet.holder().unwrap();
        fleet.member(&holder).alive = true;
        let complete = |text: &str| names.iter().all(|n| text.contains(&format!("Server {}\nJob {}", n.to_uppercase(), n.to_uppercase())));
        fleet
            .rounds_until(120, |f| the_status_answers(f).iter().any(|t| complete(t)))
            .unwrap_or_else(|| panic!("a complete answer: {:?}", the_status_answers(&fleet)));
        for _ in 0..40 {
            fleet.a_round();
        }
        let answers = the_status_answers(&fleet);
        assert_eq!(answers.len(), 1, "exactly one answer: {answers:?}");
        assert_eq!(who_said(&fleet, &answers[0]), vec![next.clone()], "sent by the server that holds");
        assert_eq!(fleet.holder().as_deref(), Some(next.as_str()));
    }

    /// Whether `name` holds and its routing has a command whose every answer
    /// is in and which is not yet answered: what composing takes next.
    fn a_command_is_ready_to_answer(fleet: &AFleet, name: &str) -> bool {
        let Some(member) = fleet.members.iter().find(|m| m.name == name && m.listener.is_holding()) else { return false };
        let Some(board) = member.listener.the_board_as_last_read() else { return false };
        let routing = member.router.routing();
        routing.gathers.iter().any(|(gather, g)| {
            !g.composed
                && g.left
                && g.this_group.is_empty()
                && g.purpose != Some(crate::routing::gather::WhatAGatherIsFor::TheRollCall)
                && !board.instructions.iter().any(|e| e.operation.starts_with(&format!("{gather}-")))
        })
    }

    /// **Sol's second check, point 2: a command handed A → B → A gets one
    /// complete answer.** Each listener in turn stops the moment every answer
    /// to its run of the command is in and none is sent, so the command comes
    /// back to the first listener, which once asked every server and saw
    /// every request answered. Requires one complete answer, from the
    /// listener at the end, and the record off the board. **Failed before
    /// the fix**: the first listener ran the command again under the request
    /// identities it had already seen answered, so it asked nobody, and
    /// nothing was ever answered.
    #[test]
    fn sol_second_2_a_command_handed_from_a_to_b_and_back_to_a_is_answered_once() {
        let names = ["a", "b"];
        let (mut fleet, first) = AFleet::settled(&names);
        let second = the_others(&first, &names).remove(0);
        for name in &names {
            *lock(&fleet.member(name).jobs.0) = vec![a_rendering_job(name, "1")];
        }
        fleet.sim.the_user_types(CHAT, "/status");
        for (from, to) in [(first.clone(), second.clone()), (second.clone(), first.clone())] {
            fleet
                .rounds_until(60, |f| a_command_is_ready_to_answer(f, &from))
                .unwrap_or_else(|| panic!("{from}: every answer in, none sent: {:?}", fleet.sim.said_to_the_user()));
            assert!(the_status_answers(&fleet).is_empty());
            fleet.member(&from).alive = false;
            fleet.rounds_until(200, |f| f.holder().as_deref() == Some(to.as_str())).unwrap_or_else(|| panic!("{to} holds"));
            fleet.member(&from).alive = true;
            fleet.rounds_until(10, |f| f.holder().as_deref() == Some(to.as_str())).unwrap_or_else(|| panic!("{from} stood down"));
        }
        let complete = |text: &str| names.iter().all(|n| text.contains(&format!("Server {}\nJob {}", n.to_uppercase(), n.to_uppercase())));
        fleet
            .rounds_until(120, |f| the_status_answers(f).iter().any(|t| complete(t)))
            .unwrap_or_else(|| panic!("a complete answer: {:?}", the_status_answers(&fleet)));
        for _ in 0..40 {
            fleet.a_round();
        }
        let answers = the_status_answers(&fleet);
        assert_eq!(answers.len(), 1, "exactly one answer: {answers:?}");
        assert_eq!(who_said(&fleet, &answers[0]), vec![first.clone()], "sent by the listener at the end");
        assert!(fleet.sim.the_board_on_top().is_some_and(|b| b.commands.is_empty()), "the record is off the board");
    }

    /// **Sol's second check, point 2's other half: a command a listener has
    /// answered, whose record comes back to it on the board, is taken off.**
    /// Each listener in turn sends its answer and stops before its next edit
    /// can take the record off — the accepted case of two answers — so the
    /// first listener holds again over a board still carrying the record of
    /// a command it answered. Requires the record off the board, and no third
    /// answer. **Failed before the fix**: a command known as answered was
    /// skipped, and its record stayed on every later board.
    #[test]
    fn sol_second_2_an_answered_commands_record_that_comes_back_is_taken_off() {
        let names = ["a", "b"];
        let (mut fleet, first) = AFleet::settled(&names);
        let second = the_others(&first, &names).remove(0);
        fleet.sim.the_user_types(CHAT, "/status");
        for (from, to) in [(first.clone(), second.clone()), (second.clone(), first.clone())] {
            fleet
                .rounds_until(60, |f| a_command_is_ready_to_answer(f, &from))
                .unwrap_or_else(|| panic!("{from}: every answer in: {:?}", fleet.sim.said_to_the_user()));
            // Its answer, and nothing after it: it stops before its turn.
            let before = the_status_answers(&fleet).len();
            let member = fleet.member(&from);
            member.router.before_each_turn(&mut member.listener);
            assert_eq!(the_status_answers(&fleet).len(), before + 1, "{from} answered");
            fleet.member(&from).alive = false;
            fleet.rounds_until(200, |f| f.holder().as_deref() == Some(to.as_str())).unwrap_or_else(|| panic!("{to} holds"));
            fleet.member(&from).alive = true;
            fleet.rounds_until(10, |f| f.holder().as_deref() == Some(to.as_str())).unwrap_or_else(|| panic!("{from} stood down"));
        }
        let on_top = |f: &AFleet| f.sim.the_board_on_top().map(|b| b.commands.len());
        fleet.rounds_until(30, |f| on_top(f) == Some(0)).unwrap_or_else(|| panic!("the record is taken off: {:?}", fleet.sim.the_board_on_top().map(|b| b.commands)));
        for _ in 0..40 {
            fleet.a_round();
        }
        assert_eq!(on_top(&fleet), Some(0));
        assert_eq!(the_status_answers(&fleet).len(), 2, "no third answer: {:?}", the_status_answers(&fleet));
    }

    /// **Sol's second check, point 3: an instruction that carries a command
    /// survives its holder's death before the command is written.** A reply
    /// `/stop` to an idle server's status message is about no job; that
    /// server hands it to the listener as an instruction, acts on it and
    /// acknowledges it at once. The listener's ask takes the acknowledgement
    /// in before its routing has had a turn — as it does on a real machine,
    /// where the ask runs beside the turn — and the listener then stops.
    /// Requires one answer, from the server that takes over. **Failed before
    /// the fix**: the acknowledgement took the instruction off the board
    /// before the command's record was on it, so the next listener found
    /// neither and nobody answered.
    #[test]
    fn sol_second_3_a_reply_handed_to_the_listener_survives_its_death_before_the_command_is_written() {
        let names = ["a", "b", "c"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let idle = the_others(&holder, &names).remove(0);
        let status = fleet.sim.a_message_from_the_bot("Server idle status");
        fleet.member(&idle).store.record_the_status_message(status).unwrap();
        fleet.sim.the_user_replies_with(status, "/stop", None);
        let carrying = |f: &AFleet| {
            f.members.iter().find(|m| m.name == holder).and_then(|m| m.listener.the_board_as_last_read()).is_some_and(|b| {
                b.instructions.iter().any(|e| e.kind == AKindOfEntry::Action && e.action == crate::routing::context::AS_IF_NOT_A_REPLY)
            })
        };
        fleet.rounds_until(30, carrying).expect("the instruction is on the listener's board");
        // Every other server takes a turn, so the claimant acknowledges.
        for member in fleet.members.iter_mut().filter(|m| m.name != holder) {
            member.router.before_each_turn(&mut member.listener);
            member.listener.a_turn();
        }
        // The listener's ask takes the acknowledgement in, with no turn of
        // its routing first; then the listener stops.
        {
            let member = fleet.member(&holder);
            let ask = member.listener.the_ask_to_make().expect("the listener asks");
            let got = member.listener.client().get_updates(ask.offset, ask.wait_seconds);
            member.listener.what_the_ask_brought(ask, got);
        }
        fleet.member(&holder).alive = false;
        fleet.rounds_until(200, |f| f.holder().is_some()).expect("another server holds");
        let answered = |f: &AFleet| f.sim.said_to_the_user().iter().filter(|(_, t)| t.starts_with(NOTHING_TO_STOP)).count();
        fleet.rounds_until(120, |f| answered(f) > 0).unwrap_or_else(|| panic!("an answer: {:?}", fleet.sim.said_to_the_user()));
        for _ in 0..40 {
            fleet.a_round();
        }
        assert_eq!(answered(&fleet), 1, "{:?}", fleet.sim.said_to_the_user());
        assert_eq!(fleet.said(COULD_NOT_TELL_WHICH_JOB), 0, "{:?}", fleet.sim.said_to_the_user());
        let board = fleet.sim.the_board_on_top().unwrap();
        assert!(board.commands.is_empty() && !board.instructions.iter().any(|e| e.action == crate::routing::context::AS_IF_NOT_A_REPLY), "{board:?}");
    }

    /// **Sol's second check, point 5: a roll call's second ask the board
    /// cannot hold waits for room.** Two servers; the listener stops and the
    /// other takes over over a roster of both. Once the roll call's first ask
    /// to the gone server is on the board, the board is filled to within a
    /// few characters, so the second ask — longer than the first — does not
    /// fit when the first leaves; an entry with a long deadline leaves later.
    /// Requires the gone server off the roster, and nothing said. **Failed
    /// before the fix**: the second ask was dropped, the roll call was used
    /// up, and the gone server stayed listed.
    #[test]
    fn sol_second_5_a_second_roll_call_ask_that_does_not_fit_waits_for_room() {
        let names = ["a", "b"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let survivor = the_others(&holder, &names).remove(0);
        fleet.member(&holder).alive = false;
        fleet.rounds_until(200, |f| f.holder().as_deref() == Some(survivor.as_str())).expect("the survivor holds");
        let first_ask = |f: &AFleet| {
            f.members.iter().find(|m| m.name == survivor).and_then(|m| m.listener.the_board_as_last_read()).is_some_and(|b| {
                b.instructions.iter().any(|e| e.payload.get("purpose").and_then(Value::as_str) == Some("the roll call") && !e.operation.ends_with("-again"))
            })
        };
        fleet.rounds_until(100, first_ask).expect("the roll call asks the gone server");
        let board = fleet.member(&survivor).listener.the_board_as_last_read().unwrap();
        let mut filler = crate::routing::gather::a_state_request("filler", "machine-never", crate::routing::gather::WhatAGatherIsFor::HowIsItGoing, 1);
        filler.deadline_seconds = 150;
        fill_the_board_with(&mut fleet, &survivor, 0, board, filler);
        fleet
            .rounds_until(250, |f| the_holders_roster(f) == vec![the_machine(&survivor)])
            .unwrap_or_else(|| panic!("the roster: {:?}", the_holders_roster(&fleet)));
        assert!(fleet.sim.said_to_the_user().iter().all(|(_, t)| t.contains("An action was not confirmed")), "nothing said: {:?}", fleet.sim.said_to_the_user());
    }

    /// Thirty queued jobs with ordinary names, as a server given a night's
    /// shots holds them.
    fn a_night_of_queued_jobs(name: &str) -> Vec<AJobAsHeld> {
        (0..30)
            .map(|at| AJobAsHeld {
                job: format!("job-{name}-{at:02}"),
                label: format!("kitchen_v14_shot_{at:02}.blend"),
                generation: "1".into(),
                record_directory: true,
                rendering: None,
                waiting: Some(crate::routing::gather::AJobWaits::Queued),
            })
            .collect()
    }

    /// **Sol's second check, point 4: one server's answer too big for one
    /// message arrives in numbered parts.** Thirty queued jobs make one
    /// reply over Telegram's bound. `/stop` must offer all thirty, the server
    /// is never named as not answering, and it stays listed; `/status` names
    /// it as waiting. **Failed before the fix**: the reply was never said,
    /// its request expired, and the live server was named as not answering
    /// and taken off.
    #[test]
    fn sol_second_4_thirty_queued_jobs_on_one_server_are_answered_in_parts() {
        let names = ["a", "b"];
        let (mut fleet, holder) = AFleet::settled(&names);
        let busy = the_others(&holder, &names).remove(0);
        *lock(&fleet.member(&busy).jobs.0) = a_night_of_queued_jobs(&busy);
        fleet.sim.the_user_types(CHAT, "/stop");
        fleet
            .rounds_until(40, |f| f.sim.said_to_the_user().iter().any(|(_, t)| t.starts_with(WHICH_JOB) || t.starts_with(NOTHING_TO_STOP)))
            .unwrap_or_else(|| panic!("an answer: {:?}", fleet.sim.said_to_the_user()));
        for _ in 0..5 {
            fleet.a_round();
        }
        let said = fleet.sim.said_to_the_user();
        assert!(!said.iter().any(|(_, t)| t.contains("did not answer") || t.contains("Did not answer")), "{said:?}");
        let (_, buttons) = the_buttons_under(&fleet, WHICH_JOB);
        assert_eq!(buttons.len(), 30, "every job offered: {buttons:?}");
        assert!(the_holders_roster(&fleet).contains(&the_machine(&busy)), "the live server stays listed");
        fleet.sim.the_user_types(CHAT, "/status");
        let waiting = format!("Server {}\nkitchen_v14_shot_00.blend\nWaiting.", busy.to_uppercase());
        fleet
            .rounds_until(40, |f| f.sim.said_to_the_user().iter().any(|(_, t)| t.contains(&waiting)))
            .unwrap_or_else(|| panic!("the status: {:?}", fleet.sim.said_to_the_user()));
    }

    /// **Sol's third check: a listener whose every read of the pin takes nine
    /// seconds, and succeeds, still answers.** One server, then two; once
    /// settled, every `getChat` takes nine seconds on the machines' clock,
    /// within the thirty a read may take. Requires one complete answer to
    /// `/status`, from the listener, which still holds. **Failed before the
    /// fix**: no answer at all — each turn's read began nine seconds before
    /// the eight-second check was made, so the check never held.
    #[test]
    fn sol_third_a_listener_whose_reads_each_take_nine_seconds_answers() {
        for names in [&["a"][..], &["a", "b"][..]] {
            let (mut fleet, holder) = AFleet::settled(names);
            for name in names {
                *lock(&fleet.member(name).jobs.0) = vec![a_rendering_job(name, "1")];
            }
            fleet.sim.state().reads_take = Some((fleet.clock.clone(), Duration::from_secs(9)));
            fleet.sim.the_user_types(CHAT, "/status");
            let complete = |text: &str| names.iter().all(|n| text.contains(&format!("Server {}\nJob {}", n.to_uppercase(), n.to_uppercase())));
            fleet
                .rounds_until(40, |f| the_status_answers(f).iter().any(|t| complete(t)))
                .unwrap_or_else(|| panic!("{names:?}: a complete answer: {:?}", fleet.sim.said_to_the_user()));
            for _ in 0..20 {
                fleet.a_round();
            }
            let answers = the_status_answers(&fleet);
            assert_eq!(answers.len(), 1, "{names:?}: exactly one answer: {answers:?}");
            assert_eq!(who_said(&fleet, &answers[0]), vec![holder.clone()], "{names:?}: sent by the listener");
            assert_eq!(fleet.holder().as_deref(), Some(holder.as_str()), "{names:?}: the listener still holds");
        }
    }

    /// **Sol's third check, the other half: where reads are so slow that the
    /// listener can never be sure it alone listens, the command is answered
    /// as too slow and the listener gives up listening** — never silence. One
    /// server whose every read takes twenty-five seconds, and succeeds.
    #[test]
    fn sol_third_reads_too_slow_to_be_sure_end_in_a_clear_failure() {
        let (mut fleet, holder) = AFleet::settled(&["a"]);
        *lock(&fleet.member("a").jobs.0) = vec![a_rendering_job("a", "1")];
        fleet.sim.state().reads_take = Some((fleet.clock.clone(), Duration::from_secs(25)));
        fleet.sim.the_user_types(CHAT, "/status");
        fleet
            .rounds_until(40, |f| f.said(TELEGRAM_IS_TOO_SLOW) > 0)
            .unwrap_or_else(|| panic!("a clear failure: {:?}", fleet.sim.said_to_the_user()));
        assert!(!fleet.member(&holder).listener.is_holding(), "the listener gave up listening");
        assert_eq!(fleet.said(TELEGRAM_IS_TOO_SLOW), 1, "{:?}", fleet.sim.said_to_the_user());
        assert!(the_status_answers(&fleet).is_empty(), "{:?}", the_status_answers(&fleet));
    }
}
