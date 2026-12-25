# dry4rust

## Meaning

`dry4rust` is a `cargo` subcommand that detects duplicated and near-duplicated
code in Rust, by normalising the AST, fingerprinting it, and comparing trees
with the Dice coefficient.

It is a fork of [`cargo-dupes`](https://github.com/mpecan/cargo-dupes) by
Matjaz Domen Pecan, MIT. The engine is his work; `LICENSE` carries both
copyright notices and every source file repeats them. See `README.md`.

The repository is a workspace of four members. `core/` publishes as
`dry4rust-core`, library `dry4rust`: the analysis, `no_std` and free of every
technology. `cli/` publishes as `cargo-dry4rust`, library `dry4rust_cli`: the
command, its command line and the adapters the core's ports are given.
`validation/` drives the whole tool against the corpus in `fixture/`, which sits
outside the workspace; `xtask/` runs the gates.

`docs/ARCHITECTURE.md` maps the code and `docs/FORMULA.md` states the scoring.
`docs/ADRs/` holds the decisions this repository has settled and what forced
them; `docs/OPEN_POINTS.md` holds what is known to be wrong with the model,
which is worth reading before trusting a result. Where it is going rather than where it came from is in
`docs/dry4rust-dossier.md`, which is research and not a record.

## Boundary Rule

This repository is **SELF-CONTAINED**.

The LLM **SHALL NOT cross its boundaries without asking**.

That means:
- do not inspect, edit, or rely on files outside `dry4rust/` unless the user
  explicitly asks
- do not pull assumptions from sibling repositories or crates
- do not propose cross-repository changes by default

Upstream is the exception worth naming: `git fetch upstream` reaches
`mpecan/cargo-dupes`, and pulling from it is a deliberate act, not a default.

## Quality Gates

### Mandatory after every change

Run:

`just stage1`
`just stage2`

If either gate is not green, the work is not complete.

Both run identically on Windows, Linux and macOS, and CI runs the same two
commands -- there is no second definition of the gates to drift out of step.

Stage 1 is formatting, clippy and tests -- cargo built-ins only, so it works on
a fresh checkout. It runs with `RUSTFLAGS=-D warnings` and
`cargo clippy --workspace --all-targets`, which is stricter than a bare
`cargo test` in two ways: warnings are errors, and test targets are linted too.
Because `core`, `cli` and `xtask` set clippy's `pedantic` and `nursery` groups
to warn, that combination is what holds the tests to the same bar as the
sources. Every member forbids `unsafe` in every target, in a `[lints.rust]` of
its own: core, cli and xtask carry clippy tables of their own, and cargo does
not combine those with workspace lints.

Stage 1 does not move the lock file. `just ripe` plans each compatible move,
and the round applies it under both stages: a `cargo update` inside them would
move more than the upgrade they are checking.

Stage 2 is `cargo xtask stage2` -- a real crate under `xtask/`, gated like any
other code, rather than a script. Its gates come from serge4rust, the house's
gates as a library, taken from crates.io as `serge4rust = "0.3.7"`, and so do
the stage that runs them, the command runner, the failures, the crap4rust
report and the commit scoring. Each gate is a `Gate` implementation constructed
against a `CommandRunner` trait, so the argument lists and the failure messages
are covered by serge4rust's own integration tests. `xtask` keeps `main.rs`,
which configures them with this repository's constants, and the one gate no
other repository runs -- `DrySelfGate`, the self-run of this checkout's
dry4rust, on serge4rust's traits and covered by `xtask`'s own tests. A gate
that needs a change is changed in serge4rust and released, never patched in
place here. It runs twelve gates, in this order -- serge4rust's technology-free
gate, ten installed cargo subcommands and this checkout's own dry4rust, built
from source:

| gate | asks |
|---|---|
| Technology-free core | does `core` still touch no technology |
| `cargo stern4rust` | do the house coding rules hold |
| `cargo grout4rust` | do the house design rules hold |
| `cargo shuck4rust` | do the house test rules hold |
| `cargo shear` | is every declared dependency used, in the section that uses it |
| `cargo octopus4rust` | does any struct holding injected collaborators write two of them on one path in more methods, or tangle them more, than a threshold or its baseline allows |
| `cargo mudball4rust` | does every dependency, between files and between crates, follow the folder tree as one DAG, and has no crate grown more entangled |
| own duplication (`dry4rust`, from source) | did this change add duplicated code |
| `cargo crap4rust` | is any function complex and untested |
| `cargo twin4rust` | does every source file have a mirrored test file |
| `cargo iceberg4rust` | is any file's private implementation risk too high |
| `cargo deny` | do the dependencies carry an advisory, a refused licence or a foreign source |

The technology-free gate runs **first**. It is serge4rust's -- nothing to
install -- and asks three things of `core`: that its manifest names only
`proc-macro2`, `syn` and `thiserror`, in any section (read from
`cargo metadata --no-deps`; a package missing from the metadata fails); that
`core/src/lib.rs` carries `#![no_std]` and `#![forbid(unsafe_code)]`, which hand
`core/src` to the compiler; and that no file under `core/src` or `core/tests`
reaches `std::{env,fs,io,net,os,process}`, a printing macro, a file-system method
or `extern crate std`, read with syn so a string literal is data. The `core/src`
scan is a backstop to the compiler; `core/tests`, where std is linked, depends
on it. Calls inside a macro's arguments are not seen, and a method of one's own
named like a file-system one would be flagged -- which is why the ports'
methods are `source_files`, `read_source`, `load`, `save` and `remove`. Its fix
is moving code into `cli`, which changes what every gate behind it measures,
and it takes a second.

stern4rust runs **second** because its corrections are renames, file moves and
directory splits: a layout it is about to reject is a layout the others would
have measured for nothing. Its findings are also the cheapest to act on.

cargo-shear runs **third**, after the house rules: its corrections edit
manifests only -- a dependency removed, or moved to the section that uses it --
so they change nothing the gates behind it measure, and it takes a second. It
runs `--locked`, reading the lock file and never writing it, and
`--deny-warnings`, so an optional dependency no feature's code uses fails as an
unused one does. A dependency it cannot see used -- linked only for what it
provides, declared only to switch on a feature, used only by generated code --
goes in `[package.metadata.cargo-shear] ignored`, or the workspace's, and the
gate refuses an entry without its reason in the same table's `reasons`. The one
today is `proc-macro2`, declared for its `span-locations` feature: the code unit
extractor reads line numbers from syn's spans, and only that feature gives a
span its line. Pinned at 1.14.0, as CI installs it.

octopus4rust runs **fourth**, after cargo-shear and before mudball4rust, for
stern4rust's reason: its corrections move methods off a struct and create
files, which the folder rule then measures. It reads every member, `xtask` too,
and measures each struct holding injected collaborators -- its arms -- by its
crossings, the methods whose path writes two arms, and its knot, the arms each
method writes beyond the first, and fails on a figure at a threshold (the
tool's defaults) or above `octopus4rust-baseline.json`. The baseline holds the
one body that reached a threshold when the gate arrived (2026-12-25),
`CommandDispatcher`, at knot 8, recorded with the owner's permission; what to
do with it is in `docs/OPEN_POINTS.md`. Re-record it only to record figures
lower: `cargo octopus4rust --write-baseline`.

mudball4rust runs **fifth**, after cargo-shear, whose corrections drop
dependencies it reads, and before dry4rust, for stern4rust's reason: its
corrections are files moved between folders and functions moved between files.
It reads every member, `xtask` too, and holds each import between a crate's
files, and each dependency between the workspace's crates -- dev-dependencies
included -- to one DAG that follows the folder tree: a subfolder never imports a
file of a folder above it, and no folder's entries depend on each other in a
loop. It ranks each crate and the workspace by NCCD, each file counted as its
functions, and fails on an offence or a figure beyond
`mudball4rust-baseline.json`. `core` reached zero offences when the gate arrived
(2026-12-25), from 88: seven functions moved to the side of a loop that does the
work, and the files moved into the four folders `docs/ARCHITECTURE.md` maps,
each reaching only those before it. The baseline holds no offence, only the
figures. Re-record it only to record figures lower:
`cargo mudball4rust --write-baseline`.

dry4rust runs **sixth**, for the same reason stern4rust runs early: removing a duplicate moves code
between files, which changes what the three behind it measure. It is this
checkout's dry4rust, run with `cargo run --bin cargo-dry4rust`, never an
installed copy. A tool that enforces a check it does not pass is not worth
installing -- and a duplicate this checkout carries is one it is about to
publish.

It makes one run from the repository root with the trees it must not judge
excluded by full path -- `cli/tests` and `core/tests`, which repeat their
arrangement by design, `fixture/`, which is duplicated on purpose, and
`validation/` and `xtask/`, which are not published -- so it judges `core/src`
and `cli/src` together and sees a copy from one into the other. Each exclusion
is joined below the root a component at a time: dry4rust matches an exclusion as
a substring of a file's path, and cli gives a pattern the `/` its paths carry.
It checks with zero ceilings against
`dry4rust-baseline.json`, the duplication still there when the gate arrived. So
it fails on what a change adds, not on what it inherited; a duplicate removed is
admitted, a copy added to a recorded group is not. Exit 1 is the tool's own
"ceiling exceeded" and reads as duplication added; anything else -- 2 for a
configuration or a baseline it refused, cargo's 101 for a build that failed, or
a signal -- is serge4rust's `CouldNotRun`, "could not run, exit code 2" or
"could not run, terminated by signal", never a verdict.

It counts only code units of 25 AST nodes or more. Below that sit units whose
whole body is one call or one short struct literal -- accessors, two-field
constructors, the four `Reporter` section methods every format must write --
and at the default of 10 they form fifteen exact groups whose sameness is a
signature's, not a copy. At 25 there were four groups when the gate arrived.
Two were shared away: `TextReporter::section` now sits behind the four section
methods, and `Threshold::share_of` behind `fraction` and `percent`. The other
two, neither of which sharing would improve, were recorded. One was the
four-field constructors of `CommandDispatcher`, `CheckCommand` and
`BaselineCommand`, which store what they are given; it left with plain
constructors, which are no longer code units. The baseline holds the other:
`NodeEncoder`'s `placeholder_name` and `un_op_name`, two lookup tables over
different enums whose strings every fingerprint is computed from.

Re-record the baseline only to drop groups that are gone, never to admit new
ones, and at the same floor -- a baseline matches only at the floor it was
recorded at:
`cargo run --bin cargo-dry4rust -- dry4rust --path "$PWD" --exclude "$PWD/cli/tests" --exclude "$PWD/core/tests" --exclude "$PWD/fixture" --exclude "$PWD/validation" --exclude "$PWD/xtask" --min-nodes 25 --baseline "$PWD/dry4rust-baseline.json" baseline`.

All the house rules -- cargo-stern4rust 0.29.0's, cargo-grout4rust 0.3.0's and
cargo-shuck4rust 0.2.0's -- apply to every
member -- `core`, `cli`, `validation` and `xtask` -- with nothing skipped,
nothing selected, nothing baselined and nothing unconfigured. `stern4rust.toml`
carries no `skip`, no `rules`, no `baseline` and no `[package.*]` section, and
each tool's report ends
`baselined=0 ... rules_applied=<n> rules_skipped=0 rules_unconfigured=0`, <n>
being 21 for stern4rust, 14 for grout4rust and 8 for shuck4rust.
`docs/header.txt` holds the four-line header every `.rs` file carries and
`stern4rust.toml` names it -- in the config rather than the gate script, so a
hand-run of `cargo stern4rust` checks exactly what the gate checks.

Four lines rather than the three its sibling repositories use, because MIT
requires upstream's copyright notice to travel with the code.

The stern gate passes no `--package` at all, so one call judges every member
and the report carries one roll-up `summary:` line. `xtask` is a member and is
gated like the rest. The crate that runs the gates is not exempt from them.

There is no stern baseline. `validation`'s tests drive the whole tool against
`fixture/`, so their subject is a scenario -- check, baseline, cleanup -- rather
than a file in `core/`. While `validation` had no `src/`, `paired-test-file`
reported its ten scenario files; the rule was stood down with a `skip`, then
held in a baseline. Both are gone. `validation/src/` holds the harness the
scenarios share -- `Fixture`, `DryBinary`, `TargetDirectory`, `TextReport`,
`DuplicateGroupFixture`, each with a test file of its own -- and one thin type
per scenario:
`tests/check_scenario_tests.rs` pairs with `src/check_scenario.rs`, whose
`CheckScenario` holds the entry point those tests repeat and call. A scenario
added later gets the same pair -- a `src/<scenario>_scenario.rs` holding what
its tests repeat, and a `tests/<scenario>_scenario_tests.rs` calling it --
never a baseline entry.

Nothing is excluded. The corpus used to live under `tests/fixtures/` and had to
be excluded from the header rule; it now lives in `fixture/`, outside every
workspace member, so there is nothing for a rule to reach and nothing to
exclude. Its duplication is deliberate -- it is what the validation tests
measure -- and is never "fixed".

Stage 1 covers the workspace. The stern gate covers every member, `validation`
included. `twin4rust` and `iceberg4rust` take every member too, and in `validation` they have source to measure: each harness
and scenario file is mirrored and scored like core's.

`crap4rust` measures the two published crates, `core` and `cli`. `validation`
has source -- the harness and the scenario types its tests call -- but crap4rust
drives coverage with `-p validation`, which does not build cli's binary for the
tests that spawn it. On a clean target they fail outright; on a used one they run whatever
binary an earlier run left behind, which measures nothing about this checkout.

`crap4rust` runs at 15 -- the family's number, with no override and no
tolerance. Nothing is baselined, skipped or budgeted.

That took decomposition rather than tests. CRAP is
`complexity^2 * (1 - coverage)^3 + complexity`, so it never falls below the
complexity itself: a function of complexity 27 cannot reach 15 at any
coverage, including 100%. Three inherited functions were in that position, and
each became a struct in a file of its own with a mirrored test file --
`NearDuplicateFinder`, `UnionFind`, `SimilarityPair`, `SubUnitExtractor`,
`CommandDispatcher`. If this gate ever needs an override again, the honest
move is the one taken here: split the function.

`iceberg4rust` runs at 10 rather than the default, and that one is a real bound
-- the worst file, `core/src/parsing/rust/code_unit_extractor.rs`, is 8.55 on
cargo-iceberg4rust 0.5.0.

cargo-deny runs **last**, and is the one gate that can turn red with nothing
changed: its advisories come from the RustSec database, so a newly published
one fails an untouched checkout, and it fetches that database over the network.
That is the point of it, and running last keeps it from hiding what the house
gates say about a change. `deny.toml` is the same file in every *4rust
repository and slotgate: licences MIT, Apache-2.0 and Unicode-3.0 -- the union
of what their trees carry -- crates.io as the only source, duplicate versions a
warning, and a wildcard requirement refused except a path dependency in an
unpublished crate. An accepted advisory goes in `[advisories] ignore` with its
id and its reason. The gate fetches the advisory database first, on its own and
up to three times, then checks `--frozen` -- locked and offline -- so a fetch
that keeps failing reports the gate as unable to run, never as an advisory
found. It decodes cargo-deny's exit code, one bit per failed check, into the
checks' names; a `deny.toml` it cannot read exits 1, as advisories does, and the
streamed output says which.

`cargo install cargo-stern4rust`
`cargo install cargo-grout4rust`
`cargo install cargo-shuck4rust`
`cargo install cargo-octopus4rust`
`cargo install cargo-mudball4rust`
`cargo install cargo-crap4rust`
`cargo install cargo-twin4rust`
`cargo install cargo-iceberg4rust`
`cargo install --locked cargo-shear --version 1.14.0`
`cargo install --locked cargo-deny --version 0.20.2`

### Upgrades, planned by ripe4rust

`[workspace.metadata.ripe4rust]` in the root `Cargo.toml` declares the gates an
upgrade has to pass -- `just stage1`, then `just stage2` -- so `cargo ripe4rust`
can judge, for every upgrade the workspace could take, whether it is ripe, worth
asking about, or not yet. Its `published` names the library others depend on
from crates.io, `dry4rust-core`; cli's library, `dry4rust_cli`, is kept for its
own tests and is not one. `just ripe` runs `cargo ripe4rust plan`. The plan is
information: it applies nothing, and nothing in it is applied without a decision
of its own. An upgrade a gate turned red, or one the owner put off, is held in
`[workspace.metadata.ripe4rust.pins]`, each pin with its reason and the day to
look again; `cargo ripe4rust hold` writes the line.

`cargo install cargo-ripe4rust`

### Every commit carries core's scores

The owner's rule of 2026-11-11: every commit message carries the grip and
braintax of `core`, and their ratio, scored as the commit stages it.
`.githooks/commit-msg` runs `cargo xtask grip-braintax` on the message's file,
which writes the scores in as a paragraph of their own above the trailers:
`core`'s `grip_absolute_total` over its `total_braintax` and their ratio, under
a title naming the releases of `cargo-grip4rust` and `cargo-braintax4rust` --
scores of different releases do not compare. The files under `core/` that the
index holds are exported into a scratch directory and scored there, so nothing
unstaged counts; `cli` and `xtask` are not scored. An amend scores again, in
place of the earlier scores; a message with no words is left alone, so git
still aborts its commit; a scoring that fails stops the commit, and
`--no-verify` skips it, deliberately. Git runs a repository's own hooks only
where a clone asks it to: `just hooks`, once a clone, on each machine.
`cargo xtask grip-braintax` with no file prints the scores.

`cargo install cargo-grip4rust`
`cargo install cargo-braintax4rust`

cargo-dry4rust is deliberately not in that list; the gate builds it from this
checkout.

## Technology-free core

`core` touches no technology, so mutation testing it needs nothing but its own
tests: `.cargo/mutants.toml` scopes cargo-mutants to `core/src`, and each mutant
runs `dry4rust-core`'s tests only. What the core needs from the machine is a
trait beside the records it names -- `SourceTree` and `ConfigSource` in
`core/src/input/`, `IgnoreStore` and `BaselineStore` in
`core/src/detection/suppression/`, which travel together in
`cli::ports::Ports`, and `Reporter` in `core/src/cli/output/` -- with an
in-memory fake under `core/tests/support/`, an adapter in `cli/src/system/`,
and the adapters composed in `cli`'s `EntryPoint`, the one place that prints. A new need takes the same three steps. Paths in the core are
`SourcePath`s with `/` as their only separator, converted by `cli` at the edge;
the formats the files are written in, TOML and JSON, are cli's, over records of
its own. The rules about those files stay in the core: which file wins, what a
missing baseline says, that an emptied ignore file is removed.

Publishing takes both crates, `dry4rust-core` first: `cargo publish --workspace`
orders them and skips `validation` and `xtask`, which are `publish = false`, and
`cargo publish --workspace --dry-run` is the check. The two share one version,
from `[workspace.package]`.

## Strict Rules

### Test preservation

**NEVER remove a test without explicitly asking the user first.**

If a code change causes a test to fail, the correct response is to update the
test assertion to reflect the new correct behavior — not to delete the test. A
test documents a contract. Deleting it silently removes coverage and hides
regressions.

The only acceptable reason to delete a test is if it is a deliberate exact
duplicate of another test that fully covers the same contract. Even then, ask
before deleting.

### Assertion integrity

**NEVER relax a test assertion without explicitly asking the user first.**

Relaxing means changing a specific assertion to a weaker one. If a code change
makes a previous assertion wrong, understand why, then update the assertion to
the new correct specific value — not to a weaker form that would pass
regardless of correctness.

### Visibility is not an escape hatch

`tested-public-api` asks for a test, not a smaller surface. Do not drop `pub`
to `pub(crate)` to silence it. If something is worth calling from outside, it
is worth a test; if it is not, deleting it is the honest answer.

## User coding standards

- one object per file; records where record-home puts them
- do not use fully qualified paths; use `use` imports instead
- unit tests are not allowed. Only integration tests are, under `core/tests/`
  or `cli/tests/` for a single source file, or `validation/tests/` when the subject is the
  whole tool -- a scenario, paired with its `validation/src/<scenario>_scenario.rs`
  -- or one of the harness files beside it
- no unnecessary comments in code
- no `&mut` input parameters; prefer return values (`&mut self` is allowed in
  traits and impl blocks)
- only use `pub mod` in `mod.rs` and `lib.rs`
- split test files so there is one test file per source file, named
  `<source file name>_tests.rs`
- in `all_tests.rs`, reference test files one by one without `#[path = ...]`
- apply AAA (`Arrange`, `Act`, `Assert`) structure to tests, with blank-line
  separation between the sections
- use `// Arrange & Act` if there is no separate `Arrange`
- use `// Act & Assert` if there is no separate `Act`
- add the repository copyright and license header to every Rust source file
- **test naming**: `<method>_<description>_<outcome>` where `<method>` is the
  function called in the Act section

## Upstream's lint configuration

`core/Cargo.toml` keeps upstream's `[lints.clippy]` block, and `cli/Cargo.toml` repeats it: `pedantic` and `nursery`
at warn with a documented allow-list. It is stricter than stage 1's `-D
warnings` on the default lints, it already passes, and it has caught three
newly-public functions missing `#[must_use]` during this repository's cleanup.
Keep it.
