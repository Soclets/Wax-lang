# Commit IDs before the co-author rewrite of 2026-11-29

On 2026-11-29 every commit's co-author line was rewritten to its session's current name (Wax Design Claude, Wax Ngin1
Claude, Seal Claude), which gave every commit a new ID; their files, authors and dates are unchanged. Files written
before then quote the old IDs, as `RESULTS.md`'s "at 4dbe735". Look an old ID up here to find the commit it became.
The commit that explained the old "Claude Opus 5.5" lines, 1eaddfb, was dropped. The history before the rewrite is
kept in full in the private repository Soclets/Wax-lang-backup-2026-11-29.

| Old | New | Subject |
|---|---|---|
| `3c75758` | `313831a` | start: Seal's README and decision log |
| `205ef38` | `cefb4e8` | decision.seal: Seal is an interpreted, embeddable, sandboxed scripting language inspired by Unio, in Rust (owner: too long; D1) |
| `8167694` | `5113820` | decision.seal: a script's top level runs once when loaded, and the host calls its procedures after (owner: too long; D4) |
| `ed73064` | `3877c81` | decision.seal: a procedure's parameter types may be left out when its own body decides them (owner: too long; D5) |
| `ee0d5b5` | `8ee78a6` | decision.seal: a procedure's result type may be left out too, worked out from its returns (owner: "yea"; D6) |
| `e1b89e7` | `a3fc318` | decision.seal: names have no $, and the language server colours each kind of name from the start (owner: "yea"; D7) |
| `52ef616` | `1465d56` | decision.seal: a statement ends at the end of its line, carrying on only inside an open bracket (owner: "yea"; D8) |
| `91b87a9` | `364fe20` | decision.seal: lines that open a block have no colon (owner: "yea"; D9) |
| `35f6000` | `e7ddbc7` | decision.seal: elif, taught as short for else if (owner: "yea"; D10) |
| `7a579fe` | `bdc2094` | decision.seal: built-ins touch nothing outside the script, and every door is made and named by the host (owner: "yea"; D11) |
| `5076112` | `b2f8bdb` | decision.seal: fmt is a built-in that fills in braces and gives a Text (owner: "yea"; D12) |
| `94f015d` | `2779c43` | decision.seal: a host can give its doors narrowings, working exactly like Seal's own (owner: "yea"; D13) |
| `8f88096` | `aed729d` | decision.seal: the host sets a step budget and a memory cap for each script (owner: "yea"; D14) |
| `73aa19c` | `534c0f9` | decision.seal: Unio's memory model, every variable owns its value with no garbage collector (owner: "yea"; D15) |
| `4f762cb` | `3b1a8c6` | decision.seal: Seal's types are Unio's, with Unio's rules for them (owner: "yea"; D16) |
| `3236da5` | `c5f12c1` | decision.seal: no build modes, every script loads and runs one way with every check kept (owner: too long; D17) |
| `1fef7b7` | `4867c0a` | decision.seal: floats are checked after every operation, so every failed check names its exact line (owner: "yea"; D18) |
| `c6d362d` | `b59431d` | decision.seal: Seal compares what it shares with Unio against Ralph, as a black box (owner: "yea"; D19) |
| `2828069` | `d550ca0` | house.rules: Seal's IMPLEMENTATION.md from Unio's and Cyborg's rules, printed by a startup hook, with the bedtime hook (owner: "yea") |
| `fbdf361` | `155d7a0` | decision.seal: every block closes with a plain end (owner: "yea"; D20) |
| `c1ff3bf` | `985ad08` | decision.seal: a procedure's first line is proc name[params], with optional types and returns (owner: "yea"; D21) |
| `5dd7ee8` | `d6cf107` | decision.seal: seven groups of Unio's features come into Seal as they are, in Seal's syntax (owner: too long; D22) |
| `eb16ab8` | `5d79b5b` | decision.seal: no host-given values, a script gets what it needs through doors (owner: has code; D23) |
| `bbfe250` | `b1dd810` | decision.seal: names are lowercase words joined by _, the host's doors included (owner: "yea"; D24) |
| `c443bee` | `3c6cdac` | decision.seal: Seal scripts use the .seal extension (owner: "yea"; D25) |
| `ad4418f` | `1d7d8b1` | decision.seal: every message goes to the host as Unio-style text and as its separate parts (owner: "yea"; D26) |
| `0cc7992` | `21e3b2b` | house.standard: Seal's standard, ten chapters from D1 to D26, with Unio's rules read in Seal's syntax |
| `a30ff44` | `1e2ca61` | house.readme: the README points to Seal's standard |
| `f5e2563` | `019f642` | decision.seal: records, declared with record Name, built with Name[field: value], read with .field (owner: "yea"; D27) |
| `735d7d7` | `b2b6713` | decision.seal: fmt braces may hold a name followed by its fields and facts (owner: has code; D28) |
| `cfd405a` | `6084fbf` | decision.seal: & turns a Whole or a Bool into text by itself, a Float, list or record still refused (owner: "yea"; D29) |
| `a36ff7d` | `558c92d` | decision.seal: a name's type is written name: Type = value, required only when the value can't say it (owner: "yea"; D30) |
| `9e922ae` | `f3b8fb3` | decision.seal: a type with more than one blank to fill in labels each one (owner: "yea"; D31) |
| `b72bc1b` | `689946c` | decision.seal: Dict pairs keys with values, reached with key:, with a missing key as a failure (owner: "yea"; D32) |
| `e287ec8` | `e3eca12` | decision.seal: for each goes through a Dict's values, with at key name giving each key (owner: "yea"; D33) |
| `39043cf` | `fd9c21f` | fix.decisions: D33 quotes Tankun's message whole, since inline code isn't a code block |
| `ad1597b` | `ca60e63` | decision.seal: a Dict has .remove(key:), .has(key:) and .len, with Whole, Text or Bool keys (owner: "yea"; D34) |
| `b7e9148` | `e569377` | decision.seal: one construct for options, plain ones and ones carrying values, with its cases as narrowings (owner: "yea"; D35) |
| `3ee6d71` | `d28423d` | decision.seal: options are declared with one_of (owner: "yea"; D36) |
| `1f17a69` | `17bb633` | decision.seal: match reads which case a value is, covering every case (owner: "yea"; D37) |
| `42781b2` | `c03bf25` | decision.seal: no nil, might not be there is a built-in Maybe<T> (owner: "yea"; D38) |
| `9c595a0` | `1a451b4` | decision.seal: no contracts for now (owner: "yea"; D39) |
| `0c7cd82` | `8c1a036` | decision.seal: elif stays for Seal's own reasons, and D10's reason is corrected (owner: "yea"; D40) |
| `37beb89` | `312379e` | decision.seal: labels are declared with Unio's labels line at the top of the body (owner: "yea"; D41) |
| `f1435c5` | `9059ddd` | decision.seal: labels [ ] and defaults [ ], with a default written as the call would write it (owner: "yea"; D42) |
| `07fcf2c` | `6698253` | decision.seal: Unio's families, fam.proc now and fam.handler once Seal has handlers (owner: "yea"; D43) |
| `1a6fd23` | `3a7f1f5` | decision.seal: fail name fails on purpose, and a procedure's failures are worked out from its body (owner: has code; D44) |
| `a0c4042` | `3ccf532` | decision.seal: -> Type for the result and ! [ … ] for failures, in place of returns and fails (owner: "yea"; D45) |
| `5b6fef8` | `404b28c` | decision.seal: scripts are compiled at load time to bytecode, run by a register VM, with no JIT (owner: "yea. Btw, the impl-tor could decide bytecode names"; D46) |
| `73ccda2` | `acfc952` | decision.seal: one workspace of five parts, with the library alone what hosts depend on (owner: "yea"; D47) |
| `2ac6c00` | `04722eb` | decision.seal: the host's side, doors as typed Rust closures, chosen per script, errors never crashes (owner: "yea"; D48) |
| `79d0e7b` | `9011ad7` | house.design: the architecture notes gain D48's host side |
| `049e668` | `8b50b43` | decision.seal: scripts are fully separate and movable between threads, and pause through doors (owner: "yea"; D49) |
| `9f693a3` | `26f5f23` | decision.seal: the same results on every machine, bit for bit, and future maths functions correctly rounded (owner: "yea"; D50) |
| `255a474` | `d5cb9c5` | decision.seal: each call into a script is a task, one runs at a time, switching only at pauses (owner: "yea"; D51) |
| `e7008a9` | `a408505` | decision.seal: where a script can pause is worked out, and the language server marks it (owner: "yea"; D52) |
| `376f1f6` | `7e79d70` | decision.seal: the step budget counts each run between pauses, the memory cap covers the whole script (owner: "yea"; D53) |
| `18bc7df` | `55af294` | decision.seal: the host can cancel a paused task, a failed check or limit in any task stops the whole script (owner: "yea"; D54) |
| `d108a10` | `918a7b9` | decision.seal: no units, hosts say units through their doors' labels (owner: has code; D55) |
| `0b1b048` | `4eb68c8` | decision.seal: a name made inside a block ends where the block ends, a loop's body fresh each pass (owner: has code; D56) |
| `029facd` | `fa26f10` | test.seal: Seal's first 14 tests and the test host's doors (owner: "yea") |
| `3d361ab` | `8d156b9` | rule.prompting: read the model's own prompting guide and any guide it points to, or the general one if it has none (owner: "update rule") |
| `f3ed294` | `e31c3c7` | decision.seal: performance goals, with Luau's and V8's interpreters as bars, on seven fixed benchmarks (owner: "yea. What about benchmark types. Ask Cyborg"; D57) |
| `bb64369` | `44fcab3` | decision.seal: Seal's benchmarks follow Cyborg's rules, D57's goals judged Normal against Normal (owner: "yea"; D58) |
| `1d5c214` | `6d071e9` | prompt.seal: the first building milestone, for Claude Fable 5.2 (owner: "yea, make sure it's aligned. Btw, it's Fable 5.2") |
| `5cb8b1f` | `b5ba26d` | prompt.seal: the prompt builds all of Seal as decided, except the language server (owner: "I'll say everything except editor shit") |
| `deadf42` | `7db7fec` | feature.workspace: the workspace, the reader for Seal's text, and the one command, with all 14 tests failing |
| `5de7e37` | `a38f349` | feature.check: load-time checking, with types, failures and pauses worked out |
| `23799a8` | `c810ac1` | feature.vm: bytecode compiler, register VM and the host's side; all 14 tests pass |
| `e82a94f` | `432d43b` | house.gitignore: ignore Cargo's target folder, as the building session asked |
| `416fd0d` | `496fd7d` | fix.standard.hosts: doors can have labels, as D55 has them; only defaults on doors stay open |
| `22d145b` | `52dda5d` | fix.tests.d038: the top-level list is results, so no parameter shares a top-level name |
| `de23e93` | `c832e94` | feature.host: #[derive(Seal)], an example host in the library's tests, and the first questions for the design session |
| `a337f60` | `051e18a` | feature.fuzz: the fuzzer, the Unio translator, and the comparison with Ralph, all in the one command |
| `a47952f` | `4f9bdf4` | feature.bench: six of D57's benchmarks, written plainly in Seal, Luau and JavaScript, with drivers |
| `518e0f4` | `337eb1c` | feature.vm: n-body and spectral-norm now beat Luau; the fuzzer audits every holder count |
| `47a16a1` | `38fa7d8` | feature.vm: word count now beats Luau; all six single-script benchmarks do |
| `b78b52b` | `922fb9e` | decision.seal: Seal keeps == and !=, where Unio now writes eq and not_eq (owner: too long; D59) |
| `90ed444` | `848cfa2` | fix.standard.control-flow: Seal keeps == and != by D59, now that Unio writes eq and not_eq |
| `f75554c` | `1ba74bb` | feature.bench.patrol: 1,000 patrolling scripts, with loading, resuming and host calls made cheap |
| `4a0523f` | `a039578` | decision.seal: a procedure that takes nothing has no brackets, and every call writes () (owner: "y"; D60) |
| `faaf81a` | `e04c309` | decision.seal: unread parameters and for each names take unused, a case takes out only what it reads (owner: "??"; D61) |
| `f1013e6` | `4cc5880` | feature.syntax.procedures: a procedure that takes nothing has no brackets, and is called with () (D60) |
| `bc00e11` | `5b5c75e` | decision.seal: a mut name can be changed through any depth of fields and positions (owner: "??"; D62) |
| `4b1dfb0` | `6640c33` | decision.seal: Unio's line rules in Seal's syntax, comments, blank lines, indentation, spacing, line endings (owner: "??"; D63) |
| `edc833a` | `8dbf343` | decision.seal: == and != compare two texts exactly, character by character (owner: "??"; D64) |
| `d0ea6ab` | `7792c77` | feature.check.names: unread parameters and for each names take unused; a case takes out only what it reads (D61) |
| `4c27a81` | `7a07df8` | feature.vm.text: == and != compare two texts exactly; putting texts in order stays undecided (D64) |
| `ecde185` | `f16e9f7` | decision.seal: text's length names its unit, .len.egc, .len.ucp or .len.bytes, and text is reached by code points (owner: "yea"; D65) |
| `9cb5b78` | `c75187a` | decision.seal: Seal's text defaults to graphemes for .len, [pos:], [offset:] and for each (owner: "yea"; D66) |
| `b049d93` | `ea01ae8` | feature.syntax.lines: comments, blank lines, indentation and spacing fixes, line endings and \ in text (D63) |
| `197c35b` | `e2df37f` | rule.messaging: settle a building session's whole batch of questions before sending the answers in one message (owner: "save rule? For design claude") |
| `e845183` | `8e34a63` | decision.seal: at the top level, names used only after they're made, no pausing, no return, fail or ? (owner: "Oopsies. I meant yes"; D67) |
| `efb6228` | `7b31935` | feature.vm.text: text counts and is reached by graphemes, with .len.ucp, .len.bytes and .split (D65, D66) |
| `3797b09` | `f01773f` | feature.check.top-level: reaching a name before it's made, pausing, return, fail and ? are refused at the top level (D67) |
| `be10530` | `ce63fc9` | decision.seal: Unio's return rules and its D9, nothing follows a leaving line or an if that can leave (owner: "incl"; D68) |
| `3ba0499` | `f2425eb` | fix.tests.d044: the return goes in the if's else, as D68 takes Unio's D9 |
| `1b27f37` | `9bf3fa5` | decision.seal: a for each refuses calls that can change what it goes through, and pausing over a top-level name (owner: "??"; D69) |
| `5b59778` | `d0b2fc6` | decision.seal: a value-giving call can't stand alone, nor can a line that only works out a value (owner: "??"; D70) |
| `fdb13f2` | `2c15ae0` | decision.seal: one spelling means one thing wherever it's seen, no shadowing (owner: "??"; D71) |
| `fb2b810` | `c645645` | feature.vm.changes: a mut name can be changed through any depth of fields and places (D62) |
| `bd47873` | `4c01716` | decision.seal: records inside records, and a type holding itself where a value can end (owner: "??"; D72) |
| `11b37fb` | `505e24c` | feature.check: return rules and ifs that leave, loops over top-level names, dropped values, no shadowing (D68 to D71) |
| `5425e3a` | `c4d1346` | decision.seal: a list moves freely into a limit at least as big, and fails with full into a smaller one (owner: "??"; D73) |
| `faa9173` | `0f4e4d6` | feature.check.types: records inside records, and types that hold themselves where a value can end (D72) |
| `5a9d927` | `09aac27` | feature.check.lists: a list moves freely into a limit at least as big, and can fail with full into a smaller one (D73) |
| `8c6a924` | `451594e` | feature.vm.items: a field of a list's record is read and changed in one step |
| `b73e805` | `b16dfd9` | feature.vm: list items' fields kept in registers through plain statements, and float operations joined |
| `e637bb2` | `242d6b6` | feature.check.types: a ??, a match, .add, .remove and a change by field or key say what an unknown type must be (D5) |
| `d91bd66` | `8668436` | feature.bench.results: every benchmark in every kind on Seal, Luau and Node, with the goals' verdicts |
| `3ac88e1` | `fffefd2` | feature.bench.results: the profile-guided kinds, measured with the profile tool that comes with Xcode |
| `745289c` | `b1da9f8` | house.readme: what's built, a script, how to try it and how to use it from Rust (owner: "Update README, no bench there though") |
| `026d053` | `8a55c7b` | rule.working: one-option questions, ? answers, comments above code, check other projects, guides before prompt edits (owner: "go ahead") |
| `2eb978a` | `8087518` | decision.words: record stays the word for a record (owner: "Ahhhh, keep that shi"; D74) |
| `3e5e926` | `bf11089` | decision.text: every text fills in its braces, with \{ for a brace as it is; fmt goes (owner: "yea"; D75) |
| `ff16628` | `7243fed` | decision.blocks: blocks close with end and what they close, as Unio's do (owner: "yea"; D76) |
| `bdd46a3` | `35ba58b` | decision.text: text is joined only with braces, and & goes (owner: "yea"; D77) |
| `c23eb81` | `2f28d33` | decision.looks: Seal recommends Unio's colours and font, and forces neither (owner: "yea"; D78) |
| `658437d` | `eb37604` | decision.maybe: ?? crash works on a Maybe, and ?? ignore on one is refused (owner: "yea"; D79) |
| `ec0c9f2` | `ceb04b6` | decision.failures: instead is the last line of its case (owner: "yea"; D80) |
| `3d42166` | `3f0356e` | decision.types: a procedure's header writes its types (owner: "yea"; D81) |
| `a0df39b` | `cb45657` | decision.types: a written type may leave out the parts its value shows (owner: "yea"; D82) |
| `e14bce8` | `b4ce66e` | fix.decisions: D82's words cite the sketch instead of a has-code marker the checker refused |
| `036f5ea` | `d58c74d` | decision.names: a name can't be all (owner: "yea"; D83) |
| `11c0c38` | `ff82d60` | decision.failures: a procedure that can fail writes ! [ … ] in its header (owner: "yea"; D84) |
| `e1da7d5` | `8acfca2` | decision.hosts: a host's types are used without declaring them, as doors are (owner: "yea"; D85) |
| `dd1acad` | `de6a2e0` | decision.blocks: D68 covers match, and an unread at name is marked unused (owner: "yea"; D86) |
| `4b9931c` | `4137181` | decision.labels: labelled arguments and a case's values go in declared order, unless labels.any_order (owner: too long; D87) |
| `f69a670` | `c5c6ecf` | decision.parameters: parameters sharing a type can be grouped, with a spaced colon before the group's type (owner: "yea"; D88) |
| `2856cee` | `72806a2` | decision.text: splitting by empty text is refused while loading wherever it can be seen (owner: too long; D89) |
| `9bd6ad5` | `a719a79` | decision.dict: a Dict key partway along a change is refused (owner: "??"; D90) |
| `de1b23c` | `b3b1dce` | decision.comments: a space before //, comments inside brackets, /// on any declaration, comment a keyword (owner: "yea"; D91) |
| `ef8e26f` | `f77c5e5` | decision.text: in text, \ goes only before ", \ or {, and a tab character is refused (owner: "yea"; D92) |
| `fd98f0e` | `21a7201` | decision.refusals: seven refusals the building session stopped on (owner: "yea"; D93) |
| `2980d23` | `38bdf49` | decision.text: places: in braces, as Unio has it (owner: "yea"; D94) |
| `41c31c4` | `c1687e1` | decision.compare: == and != compare records, lists, Dicts and one_ofs by their contents (owner: "yea"; D95) |
| `7a5a371` | `9471fa9` | decision.compare: < and > on text are refused, for now (owner: "yea. When the fuck is handler"; D96) |
| `2ce4711` | `c208730` | decision.handlers: handlers as Unio's, with family members written without a keyword (owner: too long; D97) |
| `677c5fe` | `d5bace6` | decision.handlers: on one line a handler follows ??, and otherwise is only a block (owner: "yea"; D98) |
| `0faa7ce` | `9727bbc` | decision.range: a range is a List<Whole> (owner: "yea"; D99) |
| `85a82ec` | `92e6ce7` | decision.text: every value shows as it's written in Seal (owner: "??"; D100) |
| `cd7f693` | `124b514` | decision.convert: be.Bool reads true or false, and other new conversions are refused (owner: "??"; D101) |
| `b833464` | `0214d9e` | decision.blocks: bare end again, with an optional, checked \\ note naming the block (owner: has code; D102) |
| `7921b69` | `47a46bd` | decision.types: a type's setting can be a top-level name made from a plain number (owner: "yea"; D103) |
| `afbaed4` | `8d01ae8` | fix.decisions: D103 quotes the question as it was asked |
| `921ce45` | `39fa797` | decision.defaults: a default is any value written out plainly, never a calculation or a call (owner: "yea"; D104) |
| `01429c1` | `b46ab87` | decision.loops: at pos and at offset are refused when going through a Dict (owner: "yea"; D105) |
| `5d529d3` | `d22e259` | decision.lines: a statement's later lines are indented one level deeper than its first (owner: "yea"; D106) |
| `a9e845d` | `fb6e6ff` | decision.maths: ranged numbers, and abs, min, max and clamp (owner: "yea"; D107) |
| `02ac886` | `ebd1517` | decision.maths: ** raises to a power (owner: "No, use `**`"; D108) |
| `7fb94d8` | `5bf797b` | decision.maths: trig in radians with .degrees versions, and pi (owner: "yea"; D109) |
| `cb6daae` | `f4df2a4` | decision.handlers: handlers live in a group.handler, reached with :: (owner: "yea"; D110) |
| `aabcfe9` | `e262d7f` | house.standard: rewrap the closer-note list |
| `e3d6722` | `7194763` | decision.units: units, as Cyborg's, as an optional layer (owner: too long; D111) |
| `27865fe` | `f7863c3` | decision.units: a unit is written bare after its number (owner: "yea"; D112) |
| `dcac48a` | `5f58f90` | decision.units: unit groups time, angle and distance (owner: "yea"; D113) |
| `b86a268` | `3a45f96` | decision.maths: lerp (owner: "yea"; D114) |
| `b593c87` | `e391d65` | decision.types: HugeWhole, a whole number of any size (owner: "yea"; D115) |
| `7a4befa` | `d9b272a` | decision.types: Decimal as IEEE decimal128, and HugeDecimal (owner: "yea, what about rational?"; D116) |
| `783f476` | `85907da` | decision.types: no rational type, for now (owner: "yea"; D117) |
| `e82e199` | `48808aa` | decision.text: {newln} and {tab} give a line break and a tab in text (owner: "yea"; D118) |
| `e2bef19` | `25ebe75` | prompt.seal: a new Opus 5.5 session carries Seal on from its files, through D118 (owner: "yea. make sure it's good") |
| `4ca1c53` | `e3e3877` | rule.git: each Seal building session has its own name, and the new one is seal opus claude (owner: too long) |
| `3bfab77` | `b568a1a` | fix.standard: chapter 7's handler call gives its one argument without a label, as its handler declares none |
| `00a33be` | `73bcc13` | decision.types: a number written beside a Decimal or HugeWhole takes that type (owner: too long; D119) |
| `68e62bc` | `6902292` | decision.units: units convert by themselves when exact, and per writes a rate anywhere (owner: "yes, but no to 3"; D120) |
| `3a77ca5` | `f2c20c3` | decision.units: a unit is a span unless marked a point with .point (owner: "yea"; D121) |
| `76b2de0` | `bd4a4e9` | decision.units: in measures a value in a unit, giving its plain number (owner: "yea"; D122) |
| `58742b0` | `5ee7217` | decision.units: a script declares its own units with group.unit (owner: "yea"; D123) |
| `e50648e` | `66ec29a` | decision.types: a Decimal never shows ~ (owner: "yea"; D124) |
| `c505615` | `b41a800` | decision.types: a Decimal keeps its trailing zeros when shown (owner: "yea"; D125) |
| `7479418` | `f9d10b9` | feature.seal.spellings: today's spellings, with every test passing again (D75, D77, D81, D84, D85, D88, D91 to D94, D97, D100, D102, D106, D118) |
| `b83dde6` | `4ae60ae` | decision.convert: converting between the number types (owner: "yea"; D126) |
| `e4b527f` | `1a610fe` | feature.seal.decisions: the smaller decisions, each stop the code had becoming its refusal or feature (D79, D80, D82, D83, D86, D87, D89, D90, D93, D95, D96, D99, D101, D103 to D105) |
| `f1237e0` | `2ca2662` | decision.types: which operations the new number types take (owner: "yea"; D127) |
| `d2d74b1` | `5ca98c9` | decision.types: a ranged number is its type plus a check, wherever a value lands (owner: "yea"; D128) |
| `f0f1a17` | `f174cac` | decision.handlers: fail in a handler is a jump, handles names anything that can fail, newln only in braces (owner: "yea"; D129) |
| `aca8a5d` | `7d34ccb` | feature.seal.handlers: handlers in handler groups, used with `??` and `include` (D97, D98, D110) |
| `67b5277` | `d22645b` | feature.seal.handlers: fail in a handler is a jump, handles names any failing procedure or built-in, newln only in braces (D129) |
| `d4668b9` | `57d0126` | house.hooks: the rules hook first says to read IMPLEMENTATION.md in full if what it prints is cut off (owner: "yea") |
| `d3f20c5` | `cdea366` | feature.seal.maths: ranged numbers, `**`, abs to clamp, the angle built-ins, `pi` and `lerp`, correctly rounded (D107 to D109, D114, D128) |
| `277be4a` | `d77defd` | decision.handlers: a handler's arguments and a ?? fallback are worked out only when the call fails (owner: "yea"; D130) |
| `9310db4` | `dc4fab0` | decision.handlers: a handler's cases may go unused at a call, an otherwise block's own may not (owner: has code; D131) |
| `8f260fb` | `a806ad0` | decision.maths: ** follows maths order, chains from the right and -2 ** 2 as -(2 ** 2) (owner: "yea"; D132) |
| `ed8b6ec` | `29622ae` | feature.seal.units: units, a host's units, D131's shared handler cases and D132's power order (D111 to D113, D120 to D123, D131, D132) |
| `268554e` | `6b79743` | decision.maths: atan2 of a point with no direction gives 0 rads (owner: "yea"; D133) |
| `57d1655` | `1ecf46b` | fix.decisions: D121's example gave a plain number where a unit goes, which D111 refuses; noted under it |
| `06e8134` | `73c52c7` | decision.units: asin, acos and atan2 give rads only when given values with units (owner: "Yea"; D134) |
| `b532141` | `44be7a7` | decision.names: a mut name that's never changed is refused (owner: "yea"; D135) |
| `489331e` | `b4b9f89` | feature.seal.numbers: HugeWhole, Decimal and HugeDecimal, and atan2's answers (D115, D116, D119, D124 to D127, D133, D134) |
| `66132a1` | `c1a0dec` | decision.hosts: a C API in its own crate, seal-c, holding the only unsafe code (owner: "yea"; D136) |
| `40ea826` | `591ebe3` | feature.seal.names: a mut name that's never changed is refused, with mut taken off as the fix (D135) |
| `a66a04f` | `f3f57f9` | decision.versions: Seal makes no compatibility promise (owner: too long; D137) |
| `d5955ef` | `44fb75e` | decision.oracle: a Seal oracle, if ever, is proven to match the standard entirely (owner: too long; D138) |
| `7bdf731` | `1957e49` | feature.seal.numbers: a HugeWhole takes units and limits, as a Whole does (D115) |
| `384d500` | `60d4717` | house.progress: the draft wordings brought up to date, 373 from the code, 156 new (C14) |
| `95cf0dd` | `f8864c5` | fix.seal.loading: a script loads from a text of its own in 8.9 µs, from 12.3 (D57) |
| `60beceb` | `5615144` | fix.seal.loading: loading from the same text and running to the first pause takes about 165 ns, from 230 (D57) |
| `3dc9f23` | `0d7fc5c` | fix.seal.loading: loading from the same text now beats Luau's; from a text of its own 8.6 µs (D57) |
| `8b86e98` | `e2fb33a` | decision.speed: fresh loading of tiny scripts stays a goal, met by a rework done later (owner: "No, fuck it, We'll do it, but later"; D139) |
| `8cb87f1` | `0bc2df4` | decision.speed: the loading rework is done now, as part of the current work (owner: "yea, I'll go shower soon anyways"; D140) |
| `5a610d8` | `0af8762` | fix.seal.loading: same-text loading 170 ns against Luau's 185, and a Decimal lives in its heap entry (D57, D116) |
| `6d82743` | `190ec3f` | decision.loading: scripts can be compiled ahead of time to bytecode files, always verified when loaded (owner: "yea"; D141) |
| `1ff07cc` | `f4e10dd` | house.design: what the design session holds for the building session, so it survives a compaction |
| `8339847` | `8563562` | feature.seal.loading: the reader borrows every name, number and text from the script, copying none (D140) |
| `6793056` | `6c19728` | feature.seal.loading: one token list for a whole script, borrowed call names, and no solving for settled procedures (D140) |
| `95dee89` | `507868f` | feature.seal.loading: the checker keeps its emptied tables between scripts on a thread (D140) |
| `524f452` | `e9cb6ec` | feature.seal.loading: the checker's names are borrowed from the script, and a call is one list of parts (D140) |
| `d862b71` | `181d5e6` | decision.speed: LuaJIT's interpreter joins Luau's as a bar Seal must beat (owner: "yea"; D142) |
| `94af41b` | `1c34fa9` | feature.seal.loading: reading, checking and compiling reuse their room, and walk the tree fewer times (D140) |
| `5748638` | `33b6a90` | decision.failures: D68's rule stays off otherwise blocks, so lines may follow one whose cases can leave (owner: "yea"; D143) |
| `158c265` | `fbe7a86` | decision.failures: instead is written use (owner: "yea"; D144) |
| `a5828d4` | `2f2053a` | decision.keywords: return is written ret, and include incl (owner: "yea"; D145) |
| `8d1e0ac` | `f1a2081` | house.design: D143 to D145 added to what the design session holds for the building session |
| `031d7aa` | `063d20d` | feature.seal.loading: loading a script from a text of its own beats Luau, 4.88 µs to 4.99 µs (D140) |
| `4b3b1b9` | `3b1e357` | feature.bench.luajit: LuaJIT's interpreter is measured as goal 1's second bar, and LuaJIT's JIT for reference (D142) |
| `d6137fb` | `ae4d555` | decision.keywords: for each is written for_each (owner: "yea"; D146) |
| `adb90f3` | `f4d48ad` | house.design: D146 and the two meanings of in added to what the design session holds |
| `651bf19` | `a21f1ea` | feature.seal.keywords: ret, use, incl and for_each, and calls whose value lands in place (D144, D145, D146) |
| `9349ad2` | `9210dd4` | decision.names: _ is the current value of what's being changed, in place of += (owner: "yea"; D147) |
| `70969a8` | `f816053` | house.design: D147 and the for_each note answer added to what the design session holds |
| `5772221` | `d6e6eab` | decision.units: measuring is written to, leaving in to for_each (owner: "yea"; D148) |
| `1e2f389` | `a4ad5ad` | house.design: D148 added to what the design session holds |
| `5d62a6b` | `3e53796` | decision.units: maths before to needs brackets (owner: "y"; D149) |
| `d4ec5a6` | `4f86a4d` | house.design: D149 added to what the design session holds |
| `d0d6ef1` | `d7604fb` | feature.seal.change: `_` reads what an `=` changes, measuring is written `to`, and calls and returns of a sum are one instruction (D147, D148, D149) |
| `1ff01b6` | `c3960c4` | feature.seal.vm: the run loop hands its rarer instructions to functions outside it, and fib(32) beats LuaJIT's interpreter (D142) |
| `4f7ebb3` | `a303a23` | house.design: Seal Opus Claude's readings of D146 and D147, reviewed, added to what the design session holds |
| `efb0b74` | `ec86e52` | feature.seal.loading: the checker's tables of names are short lists until they grow, and passes skip bodies that need nothing (D140) |
| `ca0c18d` | `a3e238f` | feature.seal.vm: the run loop keeps only what nearly every instruction uses in names of its own, and fib(32) beats LuaJIT's interpreter by 13% (D142) |
| `39ff351` | `5ce8eaf` | feature.seal.loading: a value already of the type wanted isn't landed again, and type candidates are worked out only when asked for (D140) |
| `4af193f` | `8d46bfb` | house.progress: the draft wordings taken from the code again, after D144 to D149's words |
| `3c5924d` | `ca1188d` | feature.seal.loading: a new name is looked for among the words taken before the doors' names are split (D140) |
| `43b3810` | `0e1c95b` | test.seal.decisions: today's decisions are tested in the library's own tests (D145 to D149, D17) |
| `3595092` | `3b92d27` | fix.seal.loading: a thread keeps at most a few hundred kilobytes of spare syntax lists (D140) |
| `d31efd9` | `6276a5c` | feature.seal.numbers: a HugeWhole's limits may be past a Whole's range (D115) |
| `0152d1a` | `040a325` | test.fuzz.numbers: the fuzzer makes ranged HugeWholes with edges past a Whole's range (D115, D107) |
| `fe1fda8` | `e51669c` | design.seal-c.api: the C API's shape and names, as the building session proposes them (D136) |
| `c4f1830` | `dda27b8` | design.seal-command.build: bytecode files' format, verifier and what verifying makes affordable, as proposed (D141) |
| `836ed77` | `109d398` | house.progress: the benchmarks against Luau and LuaJIT, as they stand tonight |
| `34d4bee` | `3fca46b` | house.progress: batch 1's questions are all answered (D119 to D129) and built |
| `4a186ee` | `57dd5c7` | decision.speed: fresh loading is judged against Luau, with LuaJIT's shown for reference (owner: "yea"; D150) |
| `c35a4b6` | `43173f4` | decision.hosts: the C API gives every message in parts, as well as whole (owner: "yea"; D151) |
| `e274618` | `4c94a54` | feature.seal.numbers: HugeWhole's maths gets faster methods for long numbers (D115, Building rule 5) |
| `bae5515` | `2c6d89e` | decision.hosts: a C door gets its values as an array of plain tagged values (owner: "yea"; D152) |
| `23e5e8d` | `88ea8bc` | house.design: D150 to D152 and notes on the C API proposal added to what the design session holds |
| `a2cd8ee` | `4549b9f` | feature.bench.goals: loading from a text of its own is judged against Luau, and the C API's messages come in parts (D150, D151) |
| `622d924` | `e59c1e0` | test.seal.numbers: HugeWhole, Decimal and HugeDecimal are checked against Python on random numbers (D115, D116) |
| `0509b2d` | `dbbcea0` | decision.loading: .sealc files hold one script or a bundle of many, loaded by name (owner: "yea"; D153) |
| `18c0542` | `87238b9` | decision.loading: an optional on-disk cache of compiled scripts, switched on by the host (owner: "yea"; D154) |
| `6a92a71` | `c5709f6` | house.design: D153 and D154 added to what the design session holds |
| `b299652` | `04c35b9` | test.seal.numbers: whole numbers of any size are checked against GMP, about each faster method's switch-over (D115) |
| `32d90ea` | `b3c1345` | feature.seal.numbers: Toom-Cook's three-way multiplication, and square roots that start from the top half's (D115, Building rule 5) |
| `41b4851` | `6da5b33` | decision.speed: Seal's big number types must beat Python's, later (owner: "yes, later"; D155) |
| `dd5be32` | `2385fbe` | house.design: D155 and the HugeWhole timing added to what the design session holds |
| `91cb7e9` | `add6e88` | decision.licences: Seal's licences are Unio's three (owner: "yea"; D156) |
| `e820eae` | `f3a0903` | house.design: D156 added to what the design session holds |
| `99935f2` | `669fe2d` | decision.keywords: return, include and instead come back (owner: "yea"; D157) |
| `8108312` | `20089dc` | house.design: D157 added to what the design session holds |
| `21db004` | `00581de` | decision.comparing: eq and not_eq replace == and != (owner: "yea"; D158) |
| `9833153` | `21fef8c` | house.design: D158 added to what the design session holds |
| `4284b9d` | `2735910` | design.standard: chapter 6 shows how a Maybe is made, as D38 and D35 have it |
| `acd6bc0` | `35f894e` | fix.standard: a Maybe.none needs its type written where nothing says it, as D30 has it for [] |
| `5fec53d` | `785b430` | decision.speed: D155's bar is Python's built-ins, with gmpy2 as a reference row (owner: "yea, make good prompt now?"; D159) |
| `a55832f` | `09ac656` | house.design: the prompt for Seal Opus Claude's next job, D152 to D159, big numbers, compiled files and the C API |
| `7c348db` | `1418395` | design.wordings: the design session's review of the 373 draft wordings |
| `83186ef` | `637ae27` | house.design: the next prompt is marked as pasted |
| `6618cab` | `e6abb4f` | house.design: the wording review is sent |
| `7235932` | `5fea7f0` | feature.seal.keywords: return, include, instead, eq and not_eq, the licence on every crate, and a base case's guard as one instruction (D157, D158, D156) |
| `9165293` | `53ae9b9` | feature.seal.messages: the design session's wording review, built (Unio D54) |
| `77c3c59` | `e28665f` | feature.bench.numbers: D155's benchmarks of the big number types, against Python's built-ins, with gmpy2 for reference (D155, D159) |
| `8fedef3` | `9ff71b6` | decision.macros: no macros and no comptime; generic procedures are designed on their own (owner: "yea, design generics now. Ask Cyborg"; D160) |
| `b0a0620` | `d9fd7d2` | decision.generics: generic procedures write <?Item> after their name, and calls never write the type (owner: "yea"; D161) |
| `fbfb1d4` | `de90dfa` | feature.seal.numbers: big numbers changed in place, small ones held in place, and constants made once (D155, Building rule 5) |
| `4376995` | `a42c3e0` | house.seal: test-status.json after the number work, D161's new test failing until it's built |
| `b785e1c` | `1c2f491` | feature.seal.numbers: HugeWholes and HugeDecimals changed where they sit, and big numbers' maths called straight from the loop (D155, Building rule 5) |
| `158f095` | `c617b99` | decision.terms: they're called variables, mutable with mut, immutable without (owner: "yea"; D162) |
| `4491285` | `334e7bb` | decision.methods: records and one_ofs can have methods (owner: "yea"; D163) |
| `c7440b6` | `317bd23` | house.decisions: D163's quotes rewrapped to the line length |
| `5704095` | `b749146` | feature.seal.generics: generic procedures, checked once and made concrete for each set of types their calls fill in (D161) |
| `7a50f55` | `9492849` | house.bench: results re-run, every goal met, D155's six against Python included (D155, D159) |
| `cc9b70a` | `b51d6ac` | feature.seal.messages: a named value is a variable, mutable with mut, immutable without (D162) |
| `8982ccb` | `863d2b6` | decision.methods: methods are procs inside their record or one_of, called only with a dot (owner: "yea"; D164) |
| `e553974` | `a2761ca` | decision.methods: D164's entry and standard, left out of 8982ccb by a stash in the shared folder (owner: "yea"; D164) |
| `9ab74f6` | `341b69f` | fix.tests: d164 used div.ceil, which is undecided, and a parameter named like a top-level variable (D71) |
| `9fb975a` | `324b8f0` | house.design: Seal Opus Claude's D164 build, reviewed, added to what the design session holds |
| `3777f10` | `0404c10` | decision.methods: a method that changes its value marks its first parameter mut (owner: "yea"; D165) |
| `cd17774` | `d357b22` | feature.seal.methods: methods are procs inside their record or one_of, called with a dot (D163, D164) |
| `e9f7245` | `4c91273` | feature.seal.methods: a method with a mut first parameter changes the variable it's called on (D165) |
| `1541d0a` | `6034ae5` | decision.generics: requirements on type parameters, built-ins starting with Number, and ones listing methods (owner: "yea"; D166) |
| `8ceaae9` | `8da9cbf` | decision.generics: a type meets a requirement only by saying so, meets [ ] as its first line (owner: has code; D167) |
| `6b6f20a` | `8e7f942` | feature.seal.files: .sealc files, one script or a bundle, verified when loaded, and a cache of them (D141, D153, D154) |
| `906144b` | `5d39f34` | house.seal: test-status.json with D166's new test, not built yet |
| `879c5a5` | `4f7c155` | feature.seal.generics: requirements on type parameters, Number first, and meets lines (D166, D167) |
| `6b07543` | `28fa8f5` | decision.generics: a requirement is declared with requirement, listing method headers, with ?Self (owner: has code; D168) |
| `9b95ba0` | `9845296` | feature.seal.files: loading a compiled file times its own benchmark row, and takes 2–3 µs (D141) |
| `525043d` | `31a08fc` | feature.seal.generics: requirements listing methods, met by saying so, called from generics (D168) |
| `bdb3166` | `a49e57e` | feature.seal.c: the C API, tested from C under AddressSanitizer and fuzzed through (D136, D151, D152) |
| `8c9b3e2` | `1195538` | feature.seal.c: a door call through C takes 11 ns, with its own benchmark row beside a Rust door and LuaJIT's C API (D152) |
| `78cb5bc` | `1371439` | house.seal: PROGRESS.md with C16 to C18 done, the C API's entry, and 436 draft wordings, 111 new since the review |
| `d60f846` | `2e548ea` | house.seal: the .sealc proposal says what's built; a doc comment back on its function |
| `a3fb996` | `454a2e7` | decision.loading: .sealc files can be signed with ML-DSA, and a host can require it (owner: "No, use Dih"; D169) |
| `8a53e91` | `908988b` | decision.loading: no type-following verifier; .sealc safety rests on range checks, the VM's checks and signing (owner: "yea"; D170) |
| `deea0bd` | `9aed007` | decision.speed: loading a .sealc must beat LuaJIT loading its own compiled bytecode (owner: "yea"; D171) |
| `89c85ef` | `440279d` | house.decisions: D57 points to D171; D163 to D171 added to what the design session holds |
| `b7f14a9` | `212e292` | design.wordings: the review of the 111 newer draft wordings |
| `978bcff` | `95b28ba` | feature.seal.methods: the check for lent variables runs only in scripts with a method that changes its value (D165, Building rule 5) |
| `ec1ef2a` | `c3ca4fe` | house.design: the second wording review is sent |
| `f5b027e` | `d785493` | bench: RESULTS.md re-run, with gmpy2, LuaJIT's compiled files and the C door row; every goal met (D57, D141, D152, D155) |
| `7af8c46` | `6ae03ea` | feature.seal.messages: the second wording review, built (D166, D136) |
| `af770ef` | `7ffa510` | feature.seal.files: a compiled script loads in about 1 µs, from 2.1 (D171) |
| `36d2ebf` | `afc6bec` | bench: loading a compiled file is judged against LuaJIT loading its own bytecode (D171) |
| `fc1948e` | `a6bd91e` | feature.seal.files: pause maps in two flat lists and an index read without a list; a compiled script loads in 0.83 µs (D171) |
| `092fd4e` | `7ccda8f` | house.seal: PROGRESS.md with D169 to D171, the second wording review, and 422 draft wordings, 29 new |
| `692e486` | `2a45d93` | decision.loops: for counts, for i from 1 to 3, and for_each goes through items (owner: "yea"; D172) |
| `c6249a0` | `ca36033` | decision.speed: D171's bar stays LuaJIT's, reached by storing compiled scripts as flat blocks (owner: "yea"; D173) |
| `2c0f36d` | `7dddf27` | bench: RESULTS.md re-run with D171's row: a compiled file loads in 0.97 µs against LuaJIT's 0.32 µs, not met |
| `47fe192` | `fe83c17` | feature.seal.loops: for counts, as for i from 1 to 3, and for_each goes through items (D172) |
| `f7f4d92` | `2f7cb51` | decision.loading: Seal's ML-DSA is its own, written and proven in SPARK; D169 waits for it (owner: "Nope, we're gonna impl the SPARK tomorrow"; D174) |
| `0a2df61` | `c0b6a77` | house.design: the SPARK ML-DSA project runs on Opus 5.5 at xhigh |
| `d81805f` | `6bb7230` | feature.seal.files: places, procedures and failure names stay in a compiled file's block until wanted (D173) |
| `fc6b885` | `f71d54c` | feature.seal.files: a compiled script's text and pause maps stay in its block, and verifying reuses its lists (D173) |
| `adb333b` | `83b5fb8` | decision.loading: Seal uses the fips204 crate for ML-DSA, replacing D174's SPARK project (owner: "No, we should just use Rust's crate"; D175) |
| `9791957` | `1e794c8` | feature.seal.files: a compiled script is shared as soon as it's verified, never copied after (D173) |
| `03a9708` | `def2cc3` | house.seal: PROGRESS.md with D172 and D173 |
| `5f4d0ba` | `bc5f88b` | bench: RESULTS.md re-run after D172 and D173: a compiled file loads in 0.70 µs against LuaJIT's 0.30 µs |
| `ebac20e` | `663c930` | decision.speed: D171 is met within twice LuaJIT's time, since Seal checks each file and LuaJIT doesn't (owner: "yea"; D176) |
| `a23fffb` | `954ac42` | bench: D171 is met within twice LuaJIT's time for loading its own bytecode (D176) |
| `4b7890d` | `019683d` | house.seal: PROGRESS.md with D176, and signing waiting on Tankun's OK for sha3's dependencies |
| `7871233` | `e0bca2a` | decision.loading: fips204's hashing crates are allowed too, and checking a signature runs a little unsafe (owner: "yea"; D177) |
| `fc3a773` | `15d495f` | feature.seal.signing: .sealc files signed with ML-DSA-44, and a host can require it; the same file loaded again is reused (D169, D175, D177, D176) |
| `51cfdac` | `15c5f61` | house.seal: PROGRESS.md with D169's signing, D176's reuse and D177 |
| `ae4e882` | `3d909e0` | feature.seal.files: one look at each instruction when verifying, and Seal's own type table as one flag in a file (D173) |
| `5b08790` | `1b213fb` | bench: RESULTS.md re-run with signing and reuse rows; fib against LuaJIT's interpreter (103%) and D171 (2.42×) not met |
| `c08f42d` | `d2ae58b` | feature.seal.files: a dropped compiled script's main lists are kept on the thread for the next one read (D173, D140) |
| `2e64a90` | `f799526` | feature.seal.vm: call frames at the loop's own width, and a base case's comparison looked up, 4% fewer instructions on fib (Building rule 5) |
| `3596b5a` | `9f2e5b0` | feature.seal.vm: a base case's comparison branches again, as its table lookup made fib slower |
| `8386b4f` | `b73201e` | bench: RESULTS.md on the latest commit: fib against LuaJIT's interpreter 101%, D171 2.33×, both not met; PROGRESS.md says why |
| `3a80d00` | `0ef481f` | feature.seal.signing: seal keygen writes the secret key readable by its owner only, never over another, and says to keep it out of repositories (D169) |
| `64b021d` | `5e93f58` | house.seal: PROGRESS.md with the alignment flags measured and the secret key's permissions |
| `6b96036` | `0f22add` | feature.seal.files: lists left in a file sit behind one shared allocation, so a compiled script is small again and fib runs in 29.5 ms (D173, D57) |
| `78fa1d9` | `d16cbb5` | bench: RESULTS.md with fib met again against LuaJIT's interpreter (95%); D171 at 2.25×, not met |
| `4b2755e` | `e8c5c97` | house.readme: cut to what Seal is, a script, where things are and its licences; trying it and Rust moved to docs (owner: "yea, except where it stands.") |
| `3c3ddf7` | `cc28f6b` | decision.names: Seal's first official interpreter is called Ngin1 (owner: "Btw, the first official Seal interpreter is called Ngin1"; D178) |
| `ae76a56` | `c8ff789` | house.design: the prompt for Seal Opus Claude's next job, D171's last row and the language server |
| `e8cb59d` | `d01c8b1` | house.design: the next prompt is D171's last row and what's left unbuilt, with the language server parked as Tankun decided |
| `78b4f5c` | `9ac6948` | feature.seal.doors: types that hold themselves cross between host and script, and a change at a place works out its type from a later line (D72, D5) |
| `b78fb2b` | `ca1431a` | decision.syntax: `_` is the one assumed from where it stands, so the short handler form is `_::name` (owner: "yea"; D179) |
| `8000e59` | `acf141b` | house.design: the unpasted prompt for Seal Opus Claude builds D179 first |
| `b3c43ad` | `2691a70` | feature.seal.syntax: a group's members and a call's handler are written _::name, and a bare :: is refused with _ as the fix (D179) |
| `53be029` | `e32a17f` | feature.seal.files: Seal's own type table shared by every compiled script, plain crossings read on the spot and an eight-lane checksum, 650 to 474 ns a load (D171) |
| `698f226` | `7dfba52` | house.design: the third prompt is pasted |
| `f4e027b` | `d596512` | decision.syntax: a statement holding a slide ends with `;`, on one line or split (owner: "yea"; D180) |
| `6490875` | `2e6c61c` | house.design: the reply to Seal Opus Claude's D179 and D72 report is held for the next batch |
| `eabe2a4` | `19a858b` | feature.seal.syntax: a statement holding a slide ends with ;, a split slide carrying on into lines starting with \|> (D180) |
| `ecd2a5c` | `e439c45` | feature.seal.compile: the compiler starts from the lists a dropped script left on the thread, about 4% off loading from text (D140, D57) |
| `0bdbc62` | `ec0fa4c` | house.seal.tests: D180's test formatted |
| `b9f7a8d` | `5681b35` | bench: RESULTS.md with every goal met, D171 at 187% of LuaJIT's time (532 against 285 ns) |
| `d635fa5` | `75ec006` | decision.syntax: a split slide can hold whole-line comments between its steps (owner: "yea, back to MC?"; D181) |
| `fec4f8e` | `61156a9` | decision.syntax: a handler that can jump is marked ^ (owner: "yea"; D182) |
| `73bde47` | `5b0cd56` | decision.names: Seal is renamed Wax (owner: "Rename"; D183) |
| `da093ed` | `020c4b2` | house.design: the prompt for Seal Opus Claude's next job, the Wax rename (D183), then D181 and D182 |
| `3c3d40b` | `83f83f0` | house.wax: Seal is renamed Wax in everything the building session keeps: packages, the wax command, the Rust and C APIs, messages, .wax scripts and .waxc files (D183) |
| `98a90d1` | `28b6f60` | feature.wax.syntax: a handler that can jump is marked ^, * there refused with ^ as the fix, and messages name a handler as the script wrote it (D182) |
| `5229fae` | `4dc35fb` | feature.wax.syntax: a split slide carries on past comment lines between its steps, and a blank line in one is refused (D181) |
| `bfbe48a` | `2359ae5` | house.design: the prompt for the honeycomb session, the Wax website's realistic looping landing video |
| `67c9bb9` | `a55a68c` | house.design: the honeycomb prompt is for the session Tankun named website claude |
| `ffb37a5` | `e948d05` | house.design: the honeycomb prompt's header rewrapped |
| `aadf80a` | `8c7e125` | house.design: website claude works in /Users/ts/Wax Site |
| `8d74861` | `77e52ff` | house.design: website claude commits to the private Soclets/Wax-site repo |
| `032a6a5` | `0b6f5cb` | feature.wax.syntax: a statement looks past the next line for its slide only when that line is blank or a comment (D181, D140) |
| `c64bdff` | `d619e98` | feature.wax.check: tree walks generic over their visitor, procedure names in the short-list table, and no copies in a door call's check, about 5% off loading from text (D140, D57) |
| `7a1b0b8` | `af33ac0` | bench: RESULTS.md under Wax's name with every goal met: loading from a text of its own at 91% of Luau's time, D171 at 186% of LuaJIT's |
| `799f447` | `a457fbf` | house.design: the docs name the building session's new packages, wax-lang, wax-command, wax-c, and the wax command |
| `07f9843` | `f413d69` | house.design: Seal Opus Claude's D181 and D182 wordings reviewed, all fine, held for the next batch |
| `5756520` | `4eed5ae` | house.design: the folder is now /Users/ts/Wax, noted for the building session |
| `2038d47` | `449e88c` | house.design: the folder stays /Users/ts/Seal, moved back |
| `6b56ee6` | `07ebdc9` | house.design: the D181 and D182 wordings note is sent, so it leaves the held list |
| `b30c539` | `ecacb19` | bench: Java's interpreter (java -Xint) and its warmed-up JIT measured beside the other engines, for reference, at Tankun's asking |
| `45b66d6` | `62bbb58` | bench: the patrol benchmark runs only on engines with a patrol driver, so not on Java |
| `4dbe735` | `3db86d9` | bench: RESULTS.md with Java's interpreter beside the others, for reference, and every goal met |
| `66d13bd` | `32094f0` | house.design: the prompt for Seal Opus Claude's speed job, where Luau's interpreter still wins |
| `0924e1e` | `55ff4d2` | house.design: the speed prompt holds Seal Opus Claude to D50's same-bits promise as well |
| `ffbb870` | `3447c0c` | house.design: the speed prompt adds reaching a list item's fields, where Java's interpreter wins n-body |
| `006d334` | `a293075` | feature.wax.vm: text-keyed Dict lookups twice as fast: hashes built without memory copies, kept with their text, and a read-then-set looked up once (D140, D57) |
| `8fb4666` | `6d7ef06` | feature.wax.host: a host's call reuses the last call's stack, borrows the compiled script, and finds a short name a word at a time, 40 to 37 ns (D140, D57) |
| `9d17595` | `84b79bb` | house.wax: PROGRESS.md on what the Purpose loading row measures, the first load in a fresh process |
| `ab8175d` | `7923a1e` | feature.wax.vm: a loop summing a list's floats as one instruction, and plain values set with no copy: the float loop 46 to 14 ms, the reversal 85 to 78 ms (D140, D17) |
| `2cd351c` | `2077535` | feature.wax.vm: a list item's fields copied in and out with plain stores, not the system's memory copy: n-body 64.5 to 50.6 ms (D140, D57) |
| `b0cc22c` | `f53d912` | bench: RESULTS.md after the speed job, every goal met, with the six rows before and after |
| `a579d31` | `1f35042` | decision.bench: a pandemic simulator joins the benchmarks, with no goal yet (owner: too long; D184) |
| `7700588` | `a1c56c7` | house.design: the prompt for Seal Opus Claude's pandemic simulator benchmark (D184) |
| `6497835` | `4545947` | fix.wax.compile: a list written as an empty `[]` frees the lists and records it comes to hold, and any it replaces (D14, D15) |
| `0110cd6` | `d6b70ca` | feature.bench.pandemic: the pandemic simulator in Wax, with the germs through a door, all three germs to day 200 (D184) |
| `a64c269` | `5358dc4` | feature.bench.pandemic: the pandemic simulator in plain Luau, giving the same 600 days of counts as Wax (D184) |
| `dc70531` | `d097172` | feature.bench.pandemic: the report runs the pandemic simulator on Wax, Luau and LuaJIT, every day's counts checked first (D184, D58) |
| `2a5a40a` | `c6d6c69` | house.wax: PROGRESS.md on the pandemic simulator, its germs, and where Wax's time goes in it (D184) |
| `38b6848` | `447f8f4` | bench: RESULTS.md with the pandemic simulator's rows, Wax at 124% of Luau's interpreter, every goal still met (D184) |
| `6d7f6da` | `cdb6628` | house.design: the prompt for Seal Opus Claude's second speed pass, on the pandemic simulator (D184) |
| `8cf9a8a` | `adc7af8` | house.design: today's three prompts for Seal Opus Claude are marked as pasted |
| `6f91cf1` | `439bb08` | feature.wax.vm: comparing a value with a case that carries nothing is one instruction, and no comparison asks for memory first: the pandemic simulator 1.57 to 1.28 s (D95, D184) |
| `5147c84` | `425c6aa` | feature.wax.vm: small records, cases and lists reuse the room of ones freed before, and a copy adds its holders with no list of its own: the pandemic simulator 1.28 to 1.18 s (D14, D184) |
| `45bc921` | `929db1b` | feature.wax.compile: names never read again can let their values go early, so a value changed through another name isn't copied, built but off: it would count fewer steps and less memory (D14, D15) |
| `8502cdf` | `410ccae` | decision.names: the native ahead-of-time compiler, if built, is NginWine (owner: "Y"; D185) |
| `21bfbee` | `89c8da4` | fix.wax.vm: the kept rooms live apart from the heap, made when first needed and kept out of line, so spectral Purpose and making a script are as fast as before them (D184) |
| `eba7c4e` | `54e2c3c` | bench: RESULTS.md after the pandemic simulator's speed job, Wax at 92% of Luau's interpreter (was 124%), every goal met (D184) |
| `0b9c447` | `84547cd` | decision.memory: a name lets go after its last read, and the limits count only real copies (owner: "Y"; D186) |
| `43ddf69` | `5ef49df` | feature.wax.compile: names never read again let go of their values early, with every test and fuzzed script run both ways and compared: the pandemic simulator 1.18 to 1.07 s (D186) |
| `1bbe994` | `0481831` | bench: RESULTS.md with D186, the pandemic simulator at 85% of Luau's interpreter, every goal met (D186, D184) |
| `3cba6f4` | `69a7c19` | decision.types: `Whole` is renamed `Int` (owner: "Y"; D187) |
| `e2fe1a9` | `8eb6b6e` | decision.types: `HugeWhole` is renamed `HugeInt` (owner: has code; D188) |
| `f985344` | `b8d00e8` | house.design: the prompt for Seal Opus Claude's next job: Int and HugeInt (D187, D188), then faster big numbers |
| `7b47865` | `8987baa` | feature.wax: `Whole` is `Int` and `HugeWhole` is `HugeInt` everywhere Ngin1 and its tools say them, with `be.Int`, `be.HugeInt` and `not_an_int` (D187, D188) |
| `cbcd118` | `bdb7430` | feature.bench.bignum: the fixed set for the big-number speed job: HugeInt, Decimal and HugeDecimal, five operations at two or three sizes, against Python and gmpy2 (D155, D187, D188) |
| `e6bba0c` | `01b9296` | bench: the big-number fixed set's baseline at cbcd118, before any arithmetic changes (D155) |
| `a20f780` | `7687490` | house.rules: a commit's trailer is its session's exact current name, in every repository (owner: too long) |
| `f07e3b9` | `759d455` | house.design: the trailer rule and a SPARK commit checker wait for Wax Ngin1 Claude's current job to finish |
| `48bf829` | `34e70bf` | feature.wax.numbers: powers of ten kept once worked out, a Decimal's power in 256-bit bounds, division by a power of ten through its reciprocal, no multiplying by one to line decimals up, and text without small strings (D155, D127) |
| `863d993` | `4b28aef` | feature.wax.numbers: a Decimal divided in 256-bit numbers, powers from the top bit down, and a long number times a short one in a few long rows (D155, D127) |
| `a1b8b4f` | `471bacc` | feature.wax.vm: adding, taking away and multiplying HugeInts of up to four digits each looks at each number once, with the same work counted: the fixed set's 18-digit adding 128 to 83 ms, multiplying 123 to 85 ms (D14, D115) |
| `ccad7f9` | `c347aac` | feature.wax.numbers: the quick way for + - * takes HugeInts and HugeDecimals of any size, a power that fits 128 bits in plain u128s, and numbers shown straight into the text being made (D14, D115, D116) |
| `4d9db48` | `ff87459` | feature.wax.numbers: div and rem on HugeInts take the quick way too, and a small quotient's remainder comes from it: the fixed set's 18-digit dividing 174 to 135 ms (D14, D115) |
| `e370543` | `3a37206` | bench: RESULTS.md after the big-number speed job, with the fixed set's before and after: 26 of its 40 rows at or below Python's time (was 17), every goal met (D155, D187, D188) |
| `4e9ba80` | `6baa9e6` | fix.wax.numbers: a power that outgrows 128 bits carries on from where it got to, not from the start: HugeDecimal powers of 300 digits 60 to 48 ms, HugeInt 49 to 40 ms (D115, D116) |
| `9dcd5f6` | `d6a8312` | bench: RESULTS.md at 4e9ba80, the big-number fixed set with 27 of 40 rows at or below Python's time (was 17), every goal met (D155, D187, D188) |
