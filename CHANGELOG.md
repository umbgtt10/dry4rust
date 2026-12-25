# Changelog

All notable changes to `cargo-dry4rust` are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

The library's every import follows its folder tree as one DAG, which
cargo-mudball4rust 0.1.0 holds. **Breaking for `dry4rust-core`'s library
API**: modules move and seven functions move to the types they belong
beside. The binary behaves as before.

### Changed
- **`dry4rust-core` is four folders deep in one direction.** `input::` holds
  what a run starts from, `parsing::` turns source into units, `detection::`
  finds and suppresses the groups, and `cli::` runs the commands; each
  reaches only those before it, and a port sits beside the records it names,
  so `traits::` is gone. Every module that moved, old path then new, under
  the library `dry4rust::`:
  - `source_path`, `storage_failure`, `error`, `scanner`, `threshold`,
    `analysis_config`, `config` and `file_config` -> `input::source_path`,
    `input::storage_failure`, `input::error`, `input::scanner`,
    `input::threshold`, `input::analysis_config`, `input::config` and
    `input::file_config`;
  - `traits::source_tree` and `traits::config_source` ->
    `input::source_tree` and `input::config_source`;
  - `node::*` -> `parsing::node::*`, which also takes `stable_hasher` and
    `fingerprint` -> `parsing::node::stable_hasher` and
    `parsing::node::fingerprint`;
  - `code_unit`, `code_unit_kind`, `line_span`, `sub_unit`,
    `sub_unit_extractor` and `analyzer` -> `parsing::units::code_unit`,
    `parsing::units::code_unit_kind`, `parsing::units::line_span`,
    `parsing::units::sub_unit`, `parsing::units::sub_unit_extractor` and
    `parsing::units::analyzer`;
  - `rust::*` -> `parsing::rust::*`, `rust::normalizer::*` included;
  - `analysis` -> `detection::analysis`, and `groups::findings` ->
    `detection::findings`;
  - `groups::duplicate_group` and `groups::duplication_stats` ->
    `detection::groups::duplicate_group` and
    `detection::groups::duplication_stats`;
  - `groups::near_duplicate::*` -> `detection::near_duplicate::*`;
  - `cli::suppression::*` -> `detection::suppression::*`, which also takes
    `traits::baseline_store` and `traits::ignore_store` ->
    `detection::suppression::baseline_store` and
    `detection::suppression::ignore_store`;
  - `traits::reporter` -> `cli::output::reporter`.
- **A function that closed a loop between two files moves to the side that
  does the work.** `BaselineFile::load(store, path)`,
  `IgnoreFile::load(store, root)` and `Config::load(source, root)` are
  `detection::suppression::baseline_file_reader::BaselineFileReader::new(store).load(path)`,
  `detection::suppression::ignore_file_reader::IgnoreFileReader::new(store).load(root)`
  and `input::config_reader::ConfigReader::new(source).load(root)`, as the
  writers already were. `BaselineFile::record(&analysis)` is
  `analysis.record_baseline()`. `SubUnit::extract_sub_units(node, min)` is
  `SubUnitExtractor::new(min).extract(node)`, and
  `DuplicateGroup::find_near_duplicates(units, threshold, exact)` is
  `NearDuplicateFinder::new(threshold).find(units, exact)`, the calls they
  only forwarded. `NormalizedNode::reindex_placeholders(node)` is
  `parsing::node::placeholder_reindexer::PlaceholderReindexer::reindex_placeholders(node)`.
  `rust::parser::has_test_attr` and `has_cfg_test_attr` are
  `parsing::rust::test_attributes::has_test_attr` and `has_cfg_test_attr`.
  Each does what it did; tests moved with the code they test, renamed where
  the function they call is, none was removed and no assertion changed.

- **Stage 2 gates the dependency DAG**, on serge4rust 0.3.6: `cargo
  mudball4rust` runs after cargo-shear and before dry4rust, over every member,
  against `mudball4rust-baseline.json`, which holds the figures and no
  offence.

- **Stage 2 gates the octopus structs**, on serge4rust 0.3.7: `cargo
  octopus4rust` runs after cargo-shear and before mudball4rust, over every
  member, against `octopus4rust-baseline.json`, which records the one body at
  a threshold, `CommandDispatcher` (knot 8).

### Added
- `SubUnit::into_code_unit(parent)`, the code unit a sub-unit is inside the
  function it was found in -- the conversion `Analysis` made inline.

## [0.7.0] - 2026-12-07

Every store and source tree enters through a constructor, as stern4rust
0.27.0's `constructor-injection` asks. **Breaking for `dry4rust-core`'s
library API**; the binary behaves as before.

### Changed
- **A dependency enters a type through its constructor**, as stern4rust
  0.27.0's `constructor-injection` asks: no method or free function takes a
  store or a source tree on each call. Breaking for `dry4rust-core`'s library
  API. `BaselineFile::save(store, path)` is
  `cli::suppression::baseline_file_writer::BaselineFileWriter::new(store).save(file, path)`;
  `IgnoreFile::save(store, root)` and `IgnoreFile::remove_from(store, root)`
  are `cli::suppression::ignore_file_writer::IgnoreFileWriter::new(store)`'s
  `save(file, root)` and `remove_from(root)`; the free functions
  `rust::parser::parse_file` and `parse_files` are
  `rust::tree_parser::TreeParser::new(tree)`'s methods of those names, less
  the tree. `Scanner::scan_files(tree)` is gone: it only handed the scanner
  to the tree, so a caller asks `tree.source_files(&scanner)` itself.
  `BaselineFile::load` and `IgnoreFile::load` keep their store, as
  constructors may. The binary behaves as before.

### Removed
- `just sync` and `cargo xtask sync`: stage 1 no longer starts with
  `cargo update`. `just ripe` plans each compatible move and the round applies
  it under both stages; a blind sync inside them moved more than the upgrade
  being checked.

## [0.6.0] - 2026-11-28

Breaking, in three ways. `dry4rust-core`'s public API takes syn 3's types where
0.5.0 took syn 2's. A configuration only TOML 1.1 allows is now read where 0.5.0
passed it over. And a `dry4rust.toml`, a `[package.metadata.dry4rust]` table or
a `.dry4rust-ignore.toml` that is there and cannot be read or parsed now fails
the run with exit code 2, naming the file and what the parser said, where 0.5.0
ran on the defaults without a word. Beyond those, the binary reports what 0.5.0
reported -- the syn and toml migrations were each measured byte-identical over
this family's repositories -- so no recorded fingerprint goes stale. The
library also gathers its grouping under `groups::`, and `CliOverrides` keeps
only what laying the command line over a configuration needs.

### Changed
- **A configuration dry4rust cannot read is an error, never ignored.** A
  `dry4rust.toml`, a `Cargo.toml` or its `[package.metadata.dry4rust]` table,
  or a `.dry4rust-ignore.toml` that is there and cannot be read or parsed used
  to be passed over as though it were not there: the run went ahead on the
  defaults, every limit, exclusion and suppression it stated dropped without a
  word, and `ignore` wrote a fresh file over the one it could not parse. Each
  now fails the run with exit code 2, the code every other error already
  takes, and a message naming the file and what the parser said --
  `configuration <file>: <reason>` or `ignore file <file>: <reason>`. A file
  that is not there still states nothing, and a manifest without the table
  still configures nothing. A baseline was already refused this way and still
  is. In `dry4rust-core`, `ConfigSource`'s two methods return
  `Result<FileConfig, StorageFailure>` rather than `Option<FileConfig>` --
  `Missing` for a file that is not there, `Failed` for one that cannot be read
  -- `IgnoreFile::load` returns `Result<IgnoreFile, Error>`, and `Error` gains
  `Config` and `Ignore`.
- **syn 3.** `dry4rust-core` parses with syn 3.0.10 or later instead of syn 2,
  so building `cargo-dry4rust` compiles one syn -- the 3 that clap's, serde's
  and thiserror's derives already take -- rather than two. The library's
  functions that take syn's types -- `NormalizationContext`'s,
  `PlainConstructor::is_plain`, `has_test_attr` and `has_cfg_test_attr`, and
  `CodeUnitExtractor` as a `syn::visit::Visit` -- take syn 3's, so code that
  hands them syn 2 values has to move with them. The binary's output does not
  move: every report over three of this family's repositories and over this
  one's own source -- at 10 and 25 nodes, text and JSON, with and without
  sub-function analysis, and at a similarity threshold of 0.5 -- is
  byte-identical before and after, so no recorded fingerprint goes stale.
- **toml 1.** `cargo-dry4rust` reads and writes its TOML with toml 1.2.3 or
  later instead of 0.8. Over the same repositories -- their `dry4rust.toml`
  and manifests, an ignore file written, listed, applied and cleaned up, with
  reasons holding quotes, a backslash, non-ASCII text, a newline and a tab,
  or none, and a crate's `[package.metadata.dry4rust]` -- every output and
  every ignore file written was byte-identical. What changes is a file that
  only TOML 1.1 allows -- a `\x62` escape, a trailing comma in an inline
  table: 0.8 could not parse it, so the file was passed over as though it
  were not there; toml 1 reads it. A `dry4rust.toml` holding
  `max_exact_duplicates = 0` and `exclude = ["\x62enches"]` gave `check` no
  ceiling and a pass before; it now gives the ceiling, and a duplicate fails
  the check.
- **The grouping lives under `groups::`.** `duplicate_group`,
  `duplication_stats` and `near_duplicate` move from the crate's top to
  `groups::duplicate_group`, `groups::duplication_stats` and
  `groups::near_duplicate`, beside `groups::findings`. Their types are
  unchanged.

### Added
- `groups::findings::Findings`, the four kinds of group -- exact, near and
  their sub-function counterparts -- held and filtered as one, which
  `Analysis` runs its pipeline through.
- `line_span::LineSpan`, the one count of the lines a unit spans, and
  `rust::size_floor::SizeFloor`, the one rule holding a unit to its node and
  line floors.
- `cli::output::thousands_separated::ThousandsSeparated`, the count the text
  report writes with a comma between each group of three digits.

### Removed
- `CliOverrides`'s eight getters. `apply_to` is what it is for, and the
  `with_*` setters build it.
- `cargo-dry4rust`'s `system::baseline_kind_record` module: the record of a
  baseline entry's kind is private to `system::baseline_entry_record`, the one
  file that uses it. The baseline format is unchanged.

## [0.5.0] - 2026-10-27

The binary changes in one respect: a plain constructor -- a method in an
inherent impl whose whole body builds its own type from its parameters -- is no
longer a code unit, so it is neither reported nor counted against a ceiling.
Its command line, exit codes and file formats are 0.4.0's, but at two edges: a
`.rs` file the scanner keeps whose path is not UTF-8 fails the run naming it,
and on Windows an exclusion pattern matches with either separator. The library
changes more: it is two published crates now, `dry4rust-core` -- the analysis,
`no_std` and free of technology behind ports -- and `cargo-dry4rust`, the
command and its adapters; `core/` modules are renamed, split or moved, and two
types renamed, so each file is named after its subject; the types with
behaviour keep their fields behind getters, two that have none lose theirs, and
the reporter is built where a run is composed rather than by the analysis.

### Changed
- **A plain constructor is not a code unit.** `Self { x, y }`, `Self { start:
  first }` and `Self(left, right)`, the whole body of a method in an inherent
  impl, built from that method's parameters alone, fingerprint as the struct's
  field count: stern4rust's coming `records-and-objects` rule makes every
  object have one, and two with as many fields formed an exact-duplicate group over no
  copied logic. `PlainConstructor::is_plain` decides and `CodeUnitExtractor`
  skips them; a constructor that converts, defaults or computes a field is
  analyzed as before. Trait impls' functions are unaffected
  (ADR-PlainConstructorsAreTheStructsShape).
- `DEFAULT_BASELINE_FILE` and `FORMAT_VERSION` move out of
  `suppression::baseline_file` into `suppression::baseline_constants`, a file
  of constants, which stern4rust's coming `shared-constants` rule asks of a
  public constant several files read: the baseline file reads both, and three
  test files `FORMAT_VERSION`. Their values are unchanged.
- Every source file is named after its subject, which stern4rust 0.16.0's new
  `named-subject` rule asks for. `output::json` and `output::text` are
  `cli::output::json_reporter` and `cli::output::text_reporter`. `extractor` is
  `sub_unit`, after the `SubUnit` it declares. `grouper` is `duplicate_group`,
  and `DuplicationStats` moves out of it to `duplication_stats`.
  `CodeUnitKind` moves out of `code_unit` to `code_unit_kind`.
  `rust::parser`'s visitor moves to `rust::code_unit_extractor` as
  `CodeUnitExtractor`, with `new` and `into_units` public and three tests of
  its own. `AnalysisResult` is `Analysis`. `ScanConfig` is `Scanner`, and
  `scan_files` is its method. `normalization_context` moves under
  `rust::normalizer`, the only code that uses it, which keeps the top of `src/`
  at the twenty files `directory-file-count` allows. Tests moved with the code
  they test; none was removed and no assertion changed.
- No source file with a subject holds a free function, which stern4rust
  0.17.0's new `owned-functions` rule asks for: twenty-six became associated
  functions of the type beside them. `analyze` and `analyze_units` are
  `Analysis`'s; the grouping and statistics functions are `DuplicateGroup`'s;
  `count_nodes` and `reindex_placeholders` are `NormalizedNode`'s; the
  normaliser's public entry points and helpers are `NormalizationContext`'s;
  `extract_sub_units`, `is_excluded` and `baseline_path` belong to `SubUnit`,
  `Scanner` and `BaselineFile`. `output::reporter::display_path`, beside a trait
  that cannot hold it, is `cli::output::display_path::DisplayPath::of`, with its
  three tests. All twenty-four stern4rust rules apply to every member.
- The node kinds each have a file of their own, which stern4rust's coming
  `record-home` rule asks of a type the public API names. `node` is a folder:
  `node::normalized_node::NormalizedNode`, `node::node_kind::NodeKind`,
  `node::literal_kind::LiteralKind`, `node::placeholder_kind::PlaceholderKind`,
  `node::bin_op_kind::BinOpKind` and `node::un_op_kind::UnOpKind`, with
  `node::node_encoder` and `node::placeholder_order_collector` beside them. Its
  directory slot comes from the reporters: `output::*` is `cli::output::*`, the
  command line being their only user, and `DuplicationStats`, which the analysis
  computes, is `duplication_stats::DuplicationStats`. Tests moved with the code
  they test; none was removed and no assertion changed.
- `validation` pairs its scenario files with source instead of baselining
  `paired-test-file`. Its shared harness moved out of `tests/common.rs` into
  `validation/src/`, one type per file -- `Fixture` (`path`, `analysed`,
  `analysed_with_sub_function`, `duplicated_crate_in`), `DryBinary`
  (`command`, `command_in`), `TextReport` (`fingerprint_in`) and
  `DuplicateGroupFixture` (`of`) -- each with a test file of its own. The ten
  scenario files are renamed `<scenario>_scenario_tests.rs`, and each pairs
  with a `src/<scenario>_scenario.rs` holding the entry point its tests call:
  the private helpers `check`, `dispatch` and `format` carried, the
  `AnalysisOutput::produce` call `pipeline` repeats, and for the other six the
  binary with `--path` already set. No test was removed and no assertion
  changed; `validation` runs 109 tests, up from 94.
- `stern4rust-baseline.json` is deleted and `stern4rust.toml` names no
  baseline. All twenty-three rules apply to every member with nothing skipped and
  nothing baselined: `offences=0 baselined=0 rules_applied=24`.
- No return type holds a tuple whose elements only their position tells apart,
  which stern4rust's coming `distinct-tuple-elements` rule asks for.
  `SimilarityPair::key` returns a `near_duplicate::pair_key::PairKey`, whose
  `low` and `high` say which index is which, and the near-duplicate finder keys
  its scores by it. `NormalizationContext::normalize_item_fn` and
  `normalize_impl_item_fn` return a `rust::normalizer::normalized_fn::NormalizedFn`
  naming the `signature` and the `body`, and `normalize_impl_block` pairs one
  with each method's name.
- `NormalizationContext` is implemented in one file, which stern4rust's coming
  `implemented-in-one-file` rule asks for. Its methods sat in five --
  `normalization_context.rs`, `normalize.rs`, `expr.rs`, `pat.rs` and
  `helpers.rs` -- and are all in `rust::normalizer::normalization_context` now,
  with their 79 tests in its test file; the four modules that held only impl
  blocks are gone. Nothing they declared changes its name or its path.
- Parsing fails with the crate's own `error::Error` rather than a `String` or a
  boxed `dyn Error`, which stern4rust's coming `typed-errors` rule asks of a
  library's public functions. `LanguageAnalyzer::parse_file` returns
  `Result<Vec<CodeUnit>, Error>` -- an implementor of the trait changes its
  signature -- and `rust::parser::parse_source` and `parse_file` do too. Two
  variants are new, `Read` and `Parse`, each naming the file and why, worded
  as the warnings were.
- **Objects keep their fields private behind getters**: they have behaviour,
  and stern4rust's coming `records-and-objects` rule asks an object to hide its
  fields. `Analysis`, `AnalysisOutput`, `BaselineEntry`, `BaselineFile`,
  `CheckThresholds`, `CliOverrides`, `CommandOutcome`, `Config`,
  `DuplicateGroup`, `DuplicationStats`, `IgnoreFile`, `NormalizedNode`,
  `Scanner`, `SimilarityPair` and `SubUnit`, whose fields were `pub` in 0.4.0,
  are read through a getter named after each field and built through a
  constructor -- `Config`, `CliOverrides` and `DuplicationStats`, the widest,
  from `Default` with a `with_<field>` step per field. `JsonReporter`'s and
  `TextReporter`'s `base_path` and `Scanner`'s exclude patterns are read only
  inside their own types and have no getter. `CommandOutcome::into_parts` hands
  its verdict and its text away together. `CodeUnit`, `CodeUnitKind`
  (`Function`), `Fingerprint`, `NodeKind` (`None`), `NormalizedNode` and
  `DuplicationStats` derive `Default`.
- `cli::output::check_breach::CheckBreach` and `cli::ignore_entry_line::IgnoreEntryLine`
  are records: their fields are `pub` and their getters and constructors are
  gone, for stern4rust's coming `records-and-objects` rule. Build them by
  literal, `CheckBreach { message, groups, of_exact }` and
  `IgnoreEntryLine { entry }`, and read the `message`, `groups` and `of_exact`
  fields where `message()`, `groups()` and `is_of_exact()` were.
- `AnalysisOutput` no longer carries a reporter, for stern4rust's coming
  `injected-dependencies` rule -- a field declared as a trait holds only what
  the caller passed in. Its `reporter` field is gone, and `produce` and
  `produce_ignoring_baseline` no longer take an `OutputFormat`.
  `CommandDispatcher::new` takes the `&dyn Reporter` to write through in place
  of the format, and `EntryPoint` builds that reporter from `--format`. What
  is printed is unchanged.
- **Two published crates** (`docs/history/[IMPLEMENTED] CORE_CLI_SPLIT.md`,
  ADR-TechnologyFreeCore). `cargo-dry4rust` is now the
  command-line crate, `cli/`: the binary and a library `dry4rust_cli`. The
  analysis library `dry4rust` is published by the new package `dry4rust-core`,
  `core/`, which no longer depends on clap; a dependent switches
  `cargo-dry4rust` for `dry4rust-core` and keeps its `dry4rust::` paths.
  `cli::entry_point::EntryPoint` is `dry4rust_cli::invocation::args::Args`, the
  parsed command line with `command`, `format`, `overrides` and `root`, beside
  `dry4rust_cli::invocation::entry_point::EntryPoint::run`;
  `cli::output_format::OutputFormat` is `dry4rust_cli::invocation::output_format`.
  `cli::command::Command` is a plain enum; the command line that spells it is
  `dry4rust_cli::invocation::cli_command::CliCommand`, whose `command()` hands
  it over. The members share one version from `[workspace.package]`, and every
  member forbids `unsafe` in every target.
- `suppression` moves under `cli`: `dry4rust::suppression::*` is
  `dry4rust::cli::suppression::*`, the ignore file and the baseline beside the
  commands that write them. `core/src` holds five subfolders, the most
  stern4rust's `directory-subfolder-count` allows, and the split needs room for
  a sixth, `traits/`.
- **Paths are `SourcePath`s, and the source tree is a port.**
  `source_path::SourcePath` -- a path held as text, `/` its only separator,
  compared by component -- replaces `Path` and `PathBuf` in the library:
  `CodeUnit::file`, `Config`'s root and baseline, `CliOverrides::baseline`,
  `LanguageAnalyzer::parse_file`, `rust::parser::parse_source`,
  `DisplayPath::of` (now returning `&str`), `TextReporter::new`,
  `JsonReporter::new`, `GroupSection::write`, `Config::load`,
  `BaselineFile::{load, save, baseline_path}`,
  `IgnoreFile::{load, save, remove_from, path_in}`, the commands' roots, and the
  paths in `Error` and `CliError::NoSourceFiles`. `traits::source_tree::SourceTree`
  lists and reads the sources, failing with `storage_failure::StorageFailure`;
  `Scanner` keeps the rules, `descends_into` and `admits`, and
  `scan_files(&dyn SourceTree)` returns `Result<Vec<SourcePath>, StorageFailure>`.
  `Analysis::analyze`, `AnalysisOutput::{produce, produce_ignoring_baseline}`,
  `CommandDispatcher::new` and `rust::parser::{parse_file, parse_files}` take
  the tree. The walk on disk is cli's
  `system::walkdir_source_tree::WalkdirSourceTree`; core no longer depends on
  walkdir. A `.rs` file the scanner keeps whose path is not UTF-8 fails the run
  naming it, where it was analysed under a name it does not have; on Windows,
  an exclusion pattern matches with either separator. A `SourcePath` keeps the
  path as it was given beside its `/` text, and shows that: `native(given,
  separator)` builds one, `as_given` and `given_below` read it, and every
  message and report naming a path names it as the user typed it or the
  platform listed it, as 0.4.0 did.
- **The files a run reads and writes are ports.** `traits::config_source::ConfigSource`
  states what a `dry4rust.toml` or a `Cargo.toml`'s `[package.metadata.dry4rust]`
  says; `traits::ignore_store::IgnoreStore` loads, saves and removes the ignore
  file; `traits::baseline_store::BaselineStore` loads and saves a baseline. The
  four storage ports travel together in `cli::ports::Ports`. `Config::load`
  takes a `&dyn ConfigSource`; `IgnoreFile::{load, save, remove_from}`,
  `BaselineFile::{load, save}` and `BaselineFilter::load` take their store and
  fail with `StorageFailure`; the four commands, `AnalysisOutput::{produce,
  produce_ignoring_baseline}` and `CommandDispatcher::new` take theirs.
  `Analysis::{analyze, analyze_units}` take the loaded `IgnoreFile` and
  `BaselineFilter` and no longer return a `Result`. `CliError::Io` carries a
  `StorageFailure`. `FileConfig` is built with a `with_<field>` step per field
  and is no longer `Deserialize`, and `BaselineEntry`, `BaselineFile`,
  `BaselineKind`, `IgnoreEntry` and `IgnoreFile` no longer implement serde's
  traits: the formats are cli's, `system::{toml_config_source::TomlConfigSource,
  toml_ignore_store::TomlIgnoreStore, json_baseline_store::JsonBaselineStore}`
  over records of their own. The rules stay in the core: which file wins,
  that an unreadable ignore file suppresses nothing and an emptied one is
  removed, what a missing baseline says and which format it must be in. Core
  no longer depends on toml or, for its tests, on tempfile.
- **The reports are a port, and the JSON one is cli's.**
  `cli::output::reporter::Reporter` is `traits::reporter::Reporter`, and its
  methods return `Result<String, cli::output::render_failure::RenderFailure>`
  rather than `io::Result`; `CliError::Render` carries that failure.
  `cli::output::json_reporter::JsonReporter` is
  `dry4rust_cli::system::json_reporter::JsonReporter`; `TextReporter` stays.
  `CommandDispatcher::dispatch` no longer writes the analysis's warnings to
  stderr: `CommandOutcome::warnings` carries them, `with_warnings` sets them, and
  once an analysis has run a failure -- an out-of-range `check` ceiling
  included -- travels in the outcome beside them, so `EntryPoint` writes the
  warnings before the error exactly as before. `CodeUnitKind` and
  `DuplicationStats` no longer derive `Serialize`. Core no longer depends on
  serde or serde_json.
- **The library is `no_std`.** `dry4rust` builds against `core` and `alloc`
  only, and forbids `unsafe` at its crate root; it depends on proc-macro2, syn
  and thiserror, the last without its `std` feature. The collections are
  ordered ones: `Analysis::all_fingerprints` and the `live` sets that
  `IgnoreFile::{stale, without_stale}` take are `BTreeSet`s, as is the last
  argument of `Analysis::new`, and `PairKey` and `PlaceholderKind` derive
  `PartialOrd` and `Ord`. `error::Error` has no `Io` variant: nothing in the
  core reads or writes, and nothing built one.
- Stage 2 opens with a technology-free gate, "Technology-free core": core's
  manifest may name only proc-macro2, syn and thiserror in any section, its
  crate root must carry `#![no_std]` and `#![forbid(unsafe_code)]`, and no file
  under `core/src` or `core/tests` may reach `std::{env, fs, io, net, os,
  process}`, a printing macro, a file-system method or `extern crate std`.
- `.cargo/mutants.toml` scopes cargo-mutants to `core/src`, each mutant tested
  by core's own tests: 989 mutants, where an unscoped run listed 1,098 across
  the workspace, technology and gates included.

## [0.4.0] - 2026-10-10

What the library hands back, not what the tool does. The command line, the text
and JSON it prints, its exit codes, and the ignore and baseline file formats are
byte-for-byte what 0.3.0 produces: the two binaries were run side by side over
every fixture and over this crate's own source, text and JSON, across every
subcommand and through multi-step ignore -> cleanup and baseline -> check
sequences, and stdout, stderr, exit codes and files written were identical. No
fingerprint moves, so no recorded suppression goes stale.

Minor rather than patch because public signatures of the library changed, as
listed under Changed: code built against `dry4rust` as a library -- a
`Reporter` implementation, a call to a command's `run`, the normaliser
functions -- has to follow.

### Changed
- **Output is returned rather than written through a `&mut` parameter**, which
  is stern4rust 0.14.0's new `returned-mutations` rule; it found 31 offences
  here and all are cleared.
  - `Reporter`'s seven methods drop their `writer: &mut dyn io::Write` and
    return `io::Result<String>`. `GroupSection::write` returns its `String`.
  - Every command's `run` -- `StatsCommand`, `ReportCommand`, `CheckCommand`,
    `CleanupCommand`, `BaselineCommand`, `IgnoreCommand`, `IgnoredCommand` --
    and `CommandDispatcher::dispatch` drop their writer and return
    `CliResult<CommandOutcome>`: the text to print and the verdict. A breached
    `check`, and a baseline that cannot be written, travel in the outcome's
    `result` beside the text rather than as the `Err` of `run`, so their output
    still reaches stdout ahead of the error, exactly as before.
  - The normaliser's free functions that threaded a `&mut NormalizationContext`
    -- `normalize_expr`, `normalize_stmt`, `normalize_block`, `normalize_pat`,
    `normalize_type`, `normalize_macro`, `normalize_signature` -- are methods of
    the same names on `NormalizationContext`. Evaluation order is unchanged, so
    placeholder numbering is too.
- Stage 2 applies every one of stern4rust's twenty-two rules to every member
  with nothing skipped. `validation`'s `skip = ["paired-test-file"]` is gone;
  the ten scenario files it covered, which have no source file to be named
  after, are recorded in `stern4rust-baseline.json` instead, so the rule keeps
  running on `validation` and reports any scenario file added later.

### Added
- `cli::command_outcome::CommandOutcome` and
  `placeholder_order_collector::PlaceholderOrderCollector`, both public, each
  with a mirrored test file.
- A fifth stage 2 gate, second after stern4rust: this checkout's own dry4rust,
  built from source rather than installed, over `core/src` with zero ceilings
  against `dry4rust-baseline.json` at a floor of 25 AST nodes. A tool that
  enforces a check it does not pass is not worth installing. It found four
  groups; two were shared away (`TextReporter::section`, `Threshold::share_of`)
  and the baseline holds the two near-duplicate groups that remain. CI needs no
  new install for it.

## [0.3.0] - 2026-08-24

How the gates are run, not what the tool does. No detection behaviour changed,
no flag was added or removed, and no score moves. Minor rather than patch
because the workspace gained a member and the test suite grew by 63.

### Added
- `xtask/`, a real crate replacing the stage 2 PowerShell script. Each gate is a
  `Gate` implementation constructed against a `CommandRunner` trait, so the
  argument lists and failure messages are covered by 63 integration tests rather
  than being unobservable shell. It is a workspace member and is gated like the
  rest -- the crate that runs the gates is not exempt from them.
- `.github/workflows/ci.yml`: both stages on Ubuntu, Windows and macOS, for
  every pull request and every push to `main`. CI runs `just stage1` /
  `just stage2` -- the same two commands a developer runs -- so there is no
  second definition of the gates to drift out of step.

### Changed
- Gates run through `just stage1` / `just stage2` on all three platforms.
- Stage 1 now lints test targets too (`cargo clippy --workspace --all-targets`),
  which the PowerShell script never did. Combined with the `pedantic` and
  `nursery` groups `core` already enables, that surfaced 68 pre-existing
  offences across thirteen files under `core/tests/`, all fixed. Fifty-seven
  were `cargo clippy --fix` material; the rest were `collect()` into a `Vec`
  only to call `.len()`, single-item `into_iter()`, and two unseparated hex
  literals. No assertion was weakened -- `collect().len()` and `count()` yield
  the same number, so every asserted value is unchanged.
- CI checks formatting instead of applying it (`cargo fmt --check` when `CI` is
  set), so drift fails the build rather than being silently rewritten where
  nobody is there to review it. A local `just stage1` still formats in place.
- `twin4rust` and `iceberg4rust` each ran twice, once per member. They now take
  both members in a single call, verified equivalent: scoping either to
  `validation` alone scans nothing and passes vacuously, because it has no
  source files to mirror or to score.

### Removed
- `scripts/run_stage_1.ps1` and `scripts/run_stage_2.ps1`. A Windows-only gate
  is not a gate contributors on Linux or macOS can run.

## [0.2.0] - 2026-08-24

Version 0.2.0 is the first release with an engine in it. It is a fork of
[`cargo-dupes`](https://github.com/mpecan/cargo-dupes) by Matjaz Domen Pecan (MIT), with
upstream's history kept as an ancestor rather than a credit line.

### ⚠ BREAKING

- **The fingerprint format is defined by this repository and every previously recorded
  fingerprint is invalid.** It rested on `DefaultHasher`, a derived `Hash` and
  native-endian integers, so a `NodeKind` reorder, a toolchain upgrade or a different
  architecture silently repointed every entry in every ignore file. Variants are now
  written by name into a hasher this crate owns.
  **If you are upgrading, re-record your suppressions:** run
  `cargo dry4rust cleanup` to prune the entries that no longer match anything, then
  `cargo dry4rust ignore <new fingerprint>` for each one you still want suppressed.
  `cleanup --dry-run` lists them first. The fifty entries in this repository's own ignore
  file went stale for exactly this reason and were pruned in the same commit.
- **Out-of-range configuration is rejected instead of accepted.** A
  `similarity_threshold` outside `0.0..=1.0` or a `max_*_percent` outside `0.0..=100.0`
  now fails the run with a message naming the field, and exits 2. Previously
  `--threshold 5` was accepted and made the size pre-filter discard every pair, so the
  report said "no near duplicates" — the same sentence a clean codebase produces. A
  `dry4rust.toml` that has been quietly wrong will start failing.
- **Every user-facing name follows the tool.** The `clap` program name, the ignore file
  (`.dry4rust-ignore.toml`), the config file (`dry4rust.toml`) and the manifest key
  (`[package.metadata.dry4rust]`) were still upstream's. Rename your files and manifest
  section when upgrading.
- **The tree-sitter and Python backends are gone.** One crate, one language.
  `LanguageAnalyzer` stays as the injection seam.
- **`--format json` now emits one JSON document per run.** `report` was the summary
  followed by one bare array per section, each a separate top-level value, so `jq .`
  failed on it and the number of documents varied with what was found. `check` was worse:
  it printed `Check FAILED: …` as prose *between* two JSON values, which no parser could
  read at all. Both are now a single object with named keys — `report` gives
  `stats`/`exact`/`near`/`sub_exact`/`sub_near`, and `check` gives
  `stats`/`passed`/`breaches`/`exact`/`near`. Anything splitting the old output on blank
  lines needs rewriting to index by key. **Text output is unchanged.**

### Added
- **Baseline mode.** `cargo dry4rust baseline` records the duplication a codebase already
  has; `--baseline <PATH>` judges a run against that record, so `check` fails on what is
  added rather than on what was inherited. `baseline --dry-run` lists what would be
  recorded. Every summary a baseline touched states how many groups it suppressed. See
  [ADR-BaselineIsInheritedNotForgiven](docs/ADRs/ADR-BaselineIsInheritedNotForgiven.md).
- `baseline_suppressed` in the JSON summary, present only when a baseline was in effect.
- `docs/`: `ARCHITECTURE.md`, `FORMULA.md`, `OPEN_POINTS.md`, `ROADMAP.md`,
  `IMPLEMENTED-FEATURES.md`, `dry4rust-dossier.md`, and fourteen ADRs with an index.
- `LICENSE` carries both copyright notices, upstream's first, and every source file
  repeats them.
- Two quality-gate scripts, `scripts/run_stage_1.ps1` and `scripts/run_stage_2.ps1`, both
  proven to fail rather than only to pass.

### Fixed
- **Near-duplicate pairs one node apart were never compared.** The size pre-filter
  bucketed by `floor(log2(node_count))`, so a pair of 7 and 8 nodes able to score `0.933`
  fell either side of a boundary and was skipped, while pairs nearly twice apart were
  compared anyway. The filter is now the exact bound the threshold implies. Codebases
  that reported no near duplicates may now report some, and those findings were always
  there. See
  [ADR-SizeFilterIsAProvableBound](docs/ADRs/ADR-SizeFilterIsAProvableBound.md).
- **A block with one inserted statement scored as though it were unrelated.** `Block`,
  `Tuple` and `Array` children were zipped positionally, so a single insertion shifted
  every later statement out of alignment: two blocks differing by one statement scored
  `2/11`. They are now aligned by weighted longest-common-subsequence and score `10/11`.
  Kinds whose children are named slots keep positional comparison, so an `If` with a
  then-branch is still not a match for an `If` with an else-branch.
- **`CodeUnitKind` hid near duplicates that exact detection reported.** Exact grouping
  never considered kind, so a free function and a method with identical bodies were
  reported as exact duplicates while the same pair differing by one statement was
  invisible. Near-duplicate detection no longer restricts by kind.
- **Grouping depended on `HashMap` iteration order.** `UnionFind::groups` now orders
  groups by lowest member and members ascending, so the same input produces the same
  output.
- Candidate indices are carried directly rather than recovered through a
  `HashMap<*const CodeUnit, usize>` keyed on pointer identity.

### Changed
- `Config::load` and `CliOverrides::apply_to` are fallible, and thresholds are held in a
  `Threshold` newtype that cannot be built out of range. See
  [ADR-ThresholdsCarryTheirRange](docs/ADRs/ADR-ThresholdsCarryTheirRange.md).
- `cli.rs` is now `src/cli/`, one type per file: the six subcommands are command structs
  with a single `run` method.
- Four functions the CRAP gate could not admit at any coverage became five types —
  `NearDuplicateFinder`, `UnionFind`, `SimilarityPair`, `SubUnitExtractor`,
  `CommandDispatcher` — rather than the threshold being raised. See
  [ADR-DecompositionOverThresholdRelaxation](docs/ADRs/ADR-DecompositionOverThresholdRelaxation.md).
- Nine re-exports removed, so every import names the module where the symbol is defined.
- `ignore` and `baseline` became `src/suppression/`, one type per file. `IgnoreFile` has
  methods where nine free functions took it as an argument, three of them as `&mut`; every
  operation that changes the file now takes it by value and hands back the changed one.
- `config.rs` split into `Config`, `FileConfig` and `AnalysisConfig`, one per file. Three
  structs that existed only to spell out the path `package` → `metadata` → `dry4rust`
  through `Cargo.toml` are gone, replaced by navigating the parsed document.
- 565 tests, up from 213 at the fork. `stern4rust` clean with all 21 rules applied and no
  baseline; `crap4rust` clean at 15 with no override; every source file mirrored; no file
  at or above 10 on `iceberg4rust`.
- Upstream's changelog is preserved below, under its own heading, rather than replaced.

- The repository is a workspace: `core/` publishes as `cargo-dry4rust`, `validation/` is
  `publish = false` and holds the tests whose subject is the whole tool, and `fixture/`
  holds the corpus outside both. `cargo package` drops any subdirectory holding a
  `Cargo.toml`, so the corpus had been dropped from the tarball while the tests reading it
  were kept -- `cargo test` on the packaged crate gave 66 failures and now gives none. See
  [ADR-CorpusOutsideThePackage](docs/ADRs/ADR-CorpusOutsideThePackage.md).
- Both workspace members are gated. `core` takes all twenty-one house rules;
  `validation` takes twenty, with `paired-test-file` skipped by name because a crate with
  no `src/` has nothing for a test file to be named after.
- The fixture corpus carries the four-line header, and each crate keeps its code in
  `src/target.rs` behind a `src/lib.rs` that only names it -- matching the family, and
  putting productive code out of a `lib.rs` the house rules keep for registries.
- `cleanup` takes the ignore file away when it prunes the last entry, instead of writing
  back `ignore = []`. An empty suppression list makes exactly the claim no file makes, and
  `load` cannot tell them apart -- this repository acquired one of these itself when the
  fingerprint format changed and all fifty entries went stale at once.
- `main` is eleven lines. The argument mapping moved into the library as `EntryPoint`, so
  which root, which command and which overrides are things a test can call.

### Removed
- The `dupes-treesitter` and `dupes-python` crates, and the `code-dupes` multi-language
  binary. See
  [ADR-SingleCrateSingleLanguage](docs/ADRs/ADR-SingleCrateSingleLanguage.md).


## [0.1.0] - 2026-07-26

### Added
- Initial placeholder release â€” reserves the `cargo-dry4rust` name on crates.io.
- `cargo dry4rust` subcommand plumbing: argument forwarding in `main.rs`, `run`/`run_from_args`
  library entry points in `lib.rs`.
- No duplication analysis yet â€” the binary prints a placeholder message and exits successfully.

---

# Upstream changelog (cargo-dupes)

Everything below is the changelog of the project this was forked from, kept
verbatim so its release history is not lost.

All notable changes to this project will be documented in this file.
See [conventional commits](https://www.conventionalcommits.org/) for commit guidelines.

---
## [0.1.5](https://github.com/mpecan/cargo-dupes/compare/cargo-dupes-v0.1.4...cargo-dupes-v0.1.5) (2026-02-13)


### Features

* composite fingerprints for near-duplicate groups + cleanup command ([#11](https://github.com/mpecan/cargo-dupes/issues/11)) ([2e49add](https://github.com/mpecan/cargo-dupes/commit/2e49add086a412c6debfb34f77bc1dbe5087c519))

## [0.1.4](https://github.com/mpecan/cargo-dupes/compare/cargo-dupes-v0.1.3...cargo-dupes-v0.1.4) (2026-02-11)


### Features

* add percentage-based duplication thresholds to check ([#8](https://github.com/mpecan/cargo-dupes/issues/8)) ([f528953](https://github.com/mpecan/cargo-dupes/commit/f528953f0ebb1aeb1d67773094ca1012ebf45657))


### Bug Fixes

* make all check thresholds default to disabled when not set ([#10](https://github.com/mpecan/cargo-dupes/issues/10)) ([de3743f](https://github.com/mpecan/cargo-dupes/commit/de3743f2615b9d4bc3a1f3bd077a3bbaa49efeae))

## [0.1.3](https://github.com/mpecan/cargo-dupes/compare/cargo-dupes-v0.1.2...cargo-dupes-v0.1.3) (2026-02-11)


### Features

* add --exclude-tests flag to filter out test code ([#2](https://github.com/mpecan/cargo-dupes/issues/2)) ([c116c95](https://github.com/mpecan/cargo-dupes/commit/c116c959197373664c470ea6edb00dba407c1f04))

## [0.1.2](https://github.com/mpecan/cargo-dupes/compare/cargo-dupes-v0.1.1...cargo-dupes-v0.1.2) (2026-02-11)


### Bug Fixes

* **ci:** trigger release on GitHub release instead of tag push ([#5](https://github.com/mpecan/cargo-dupes/issues/5)) ([2bc5059](https://github.com/mpecan/cargo-dupes/commit/2bc505956df8ce4b8a78e461aa038e7c1c07fc06))

## [0.1.1](https://github.com/mpecan/cargo-dupes/compare/cargo-dupes-v0.1.0...cargo-dupes-v0.1.1) (2026-02-11)


### Features

* add --min-lines filter and duplicated line statistics ([7de772b](https://github.com/mpecan/cargo-dupes/commit/7de772bda588c92d71341be0b50edfeddd26ccb5))
* add --min-lines filter and duplicated line statistics ([c47dd33](https://github.com/mpecan/cargo-dupes/commit/c47dd3348799a9f735122b29de2af92c49c7b02c))
* initial implementation of cargo-dupes ([5c8b4c1](https://github.com/mpecan/cargo-dupes/commit/5c8b4c1c47eb1a1c89a380e44a7adb53d24cb905))


### Bug Fixes

* **ci:** upgrade cocogitto-action from v3 to v4 ([b5621a6](https://github.com/mpecan/cargo-dupes/commit/b5621a66042da23cc8936d4070b4b15a975c491f))


### Documentation

* update CLAUDE.md for --min-lines and line stats ([faac27b](https://github.com/mpecan/cargo-dupes/commit/faac27b1fb913511d33a3249ff912478799d6c3b))
* update README with --min-lines flag and line stats output ([c21ec7c](https://github.com/mpecan/cargo-dupes/commit/c21ec7c9daeccfef6bc8734f6dc7b06b157ddd68))

## [0.1.0] - 2026-02-10

### Initial Release
- AST-based duplicate and near-duplicate code detection
- Text and JSON output formats
- CLI with report, stats, check, ignore, and ignored subcommands
- Configuration via dupes.toml or Cargo.toml metadata

