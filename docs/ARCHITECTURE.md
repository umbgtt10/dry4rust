# Architecture

`cargo-dry4rust` answers one question: which pieces of this codebase are the
same piece written twice.

It answers it structurally. Source is parsed to an AST, the AST is normalised
until incidental differences disappear, and what remains is hashed for exact
matches and compared tree-to-tree for near ones. Nothing is inferred from
names, comments or formatting, because all three are exactly what a copied
block changes first.

Two published crates. `core/` -- `dry4rust-core`, library `dry4rust` -- is
the analysis: `#![no_std]`, `#![forbid(unsafe_code)]`, depending on proc-macro2,
syn and thiserror only, and touching no file system, process, environment or
format. It declares a trait for everything it needs from the machine, and
`cli/` -- `cargo-dry4rust`, library `dry4rust_cli` -- implements those traits,
parses the command line, prints, and returns the exit code. `cli` depends on
`core`, never the reverse.

`core/src` holds 100 source files, roughly 7,000 lines, one object each and
records where `record-home` puts them. Beside `lib.rs` sits one file,
`command_dispatcher`, which nothing else in the crate imports, and four
directories, each answering one question, in the order they depend on each
other:

- `input/`, what a run starts from: the paths and the walk, the source tree
  and the configuration sources -- `SourceTree` and `ConfigSource` beside
  what they name -- the configuration they assemble, its thresholds, and the
  errors and storage failures reading them can end in.
- `parsing/`, source turned into units: `node/`, the normalised tree, the
  kinds its nodes are named by, its encoder, hasher and fingerprint, and the
  placeholder collector and reindexer that read it; `units/`, the code units,
  the sub-units inside a body and `LanguageAnalyzer`, the port that makes them;
  and `rust/`, the only `LanguageAnalyzer` there is.
- `detection/`, what an analysis finds: `Analysis` and `Findings` over
  `groups/`, the groups and the statistics over them, `near_duplicate/`, which
  closes similar pairs into groups, and `suppression/`, the two ways
  duplication is kept out of a report, with `IgnoreStore` and `BaselineStore`
  beside the files they hold.
- `cli/`, one file per command, with `checking/`, what `check` and `cleanup`
  measure with, and `output/`, the `Reporter` port beside the documents it
  writes and the text reporter.

Every import between the crate's files follows that tree as one DAG, as
`cargo mudball4rust` holds it: a subfolder never imports a file of a folder
above it, and no folder's entries depend on each other in a loop. So `input/`
reaches nothing of the crate's, `parsing/` reaches `input/`, `detection/`
both, and `cli/` all three. A port sits beside the records it names rather
than in a folder of ports, because a folder of ports names the records of
every layer and is reached from every layer, which no DAG admits.

The house rules allow twenty files in a directory and five directories under
it, and the tests mirror the sources with `support/` beside them, so the top
of `src/` holds four directories and `tests/` five.

## Pipeline

```
  scanner        the rules of the walk -- which directories to enter, which
     |           files to keep -- asked by the SourceTree as it walks
     |
     v
  rust::parser   syn -> one CodeUnit per fn / method / closure,
                 visited by rust::code_unit_extractor
     |
     v
  rust::normalizer
                 identifiers -> positional placeholders
                 literals    -> type-preserving placeholders
                 types       -> positional placeholders
                 control flow, preserved exactly
                 macros      -> opaque nodes keyed by name
     |
     +--> node_encoder --> stable_hasher      the fingerprint
     |
     v
  duplicate_group
     |  group_exact_duplicates    equal fingerprints
     |  NearDuplicateFinder       PairScanner picks the pairs worth scoring,
     |                            UnionFind closes them into groups
     v
  ignore         drop fingerprints listed in .dry4rust-ignore.toml,
     |           loaded through the IgnoreStore before the run
     v
  baseline       drop groups a recorded baseline already accounts for,
     |           loaded through the BaselineStore, and count how many that was
     v
  output         a Reporter: text in the core, json in cli
```

The two filters are not the same thing. `ignore` drops duplication somebody
decided should stay; `baseline` drops duplication nobody has got to yet. Both
run before the statistics, so a ceiling on a percentage measures what is left.

Sub-function analysis, when enabled, re-enters at the normaliser: each
function body yields its own if-branches, match arms, loop bodies and closure
bodies as further units, which then travel the same path.

## Components

| module | responsibility |
|---|---|
| `input::scanner` | `Scanner`: the rules of the walk -- `descends_into` refuses `target/` and a hidden directory below the root, `admits` takes the extensions and the exclusions -- handed to a `SourceTree`'s `source_files`, which asks them as it walks. |
| `input::source_path` | `SourcePath`, a path held as text with `/` as its only separator, compared by component and shown as it was given. |
| `input::storage_failure` | `StorageFailure`, what a port's storage said: `Missing` or `Failed`, in the platform's words. |
| `input::source_tree` | `SourceTree`: the source files under a root, and a file's text. |
| `input::config_source` | `ConfigSource`: what a `dry4rust.toml`, or a `Cargo.toml`'s metadata table, states. |
| `detection::suppression::ignore_store` | `IgnoreStore`: the ignore file's load, save and remove. |
| `detection::suppression::baseline_store` | `BaselineStore`: a baseline's load and save. |
| `cli::output::reporter` | `Reporter`: five section methods, plus `report` and `report_check` for a whole document, failing with `RenderFailure`. |
| `parsing::units::analyzer` | `LanguageAnalyzer`, the trait every backend implements. One implementation today. |
| `parsing::rust::parser` | `syn` -> `CodeUnit`, one per function, method and closure. |
| `parsing::rust::tree_parser` | `TreeParser`, built with a `SourceTree`: reads a file, or several, and parses each with `rust::parser`. |
| `parsing::rust::code_unit_extractor` | `CodeUnitExtractor`, the visitor that walks a parsed file and keeps each unit over the floors. |
| `parsing::rust::test_attributes` | `has_test_attr` and `has_cfg_test_attr`, which tell the extractor a unit is test code. |
| `parsing::rust::size_floor` | `SizeFloor`, the floors a unit must reach -- its nodes and its lines -- the one rule a function and a closure are both held to. |
| `parsing::rust::normalizer` | The normalisation rules, and the normalised function they return. |
| `parsing::rust::normalizer::normalization_context` | `NormalizationContext`: every normalisation rule, a method per syntax category, and the placeholder counters they share, so the context that numbers the placeholders is `self` rather than a `&mut` threaded through every call. Two identifiers map to the same placeholder only within one context. |
| `parsing::rust::normalizer::normalized_fn` | `NormalizedFn`, a normalised function's signature and body, named and kept apart. |
| `parsing::node::normalized_node` | `NormalizedNode`, the normalised tree, with `NormalizedNode::count_nodes`. |
| `parsing::node::placeholder_reindexer` | `PlaceholderReindexer::reindex_placeholders`: a sub-tree's placeholders renumbered from zero per kind, in the order the collector gives them. |
| `parsing::node::node_kind` and its kinds | `NodeKind`, and `LiteralKind`, `PlaceholderKind`, `BinOpKind` and `UnOpKind` in `node::literal_kind`, `node::placeholder_kind`, `node::bin_op_kind` and `node::un_op_kind` -- the vocabulary a node is named in. |
| `parsing::node::placeholder_order_collector` | The placeholders of a tree in first-occurrence order, which is what `reindex_placeholders` renumbers by. |
| `parsing::node::fingerprint` | `Fingerprint`, a hashed `NormalizedNode`. |
| `parsing::node::node_encoder` | The byte format a fingerprint is computed over -- variants by name, children counted. |
| `parsing::node::stable_hasher` | FNV-1a 64, defined here so a fingerprint survives a toolchain upgrade. |
| `parsing::units::line_span` | `LineSpan`, the lines a unit spans, its first and its last counted: what the line floor and the statistics both count. |
| `parsing::units::sub_unit` / `sub_unit_extractor` | Compound structures inside a body, as further comparable units, each turned into a code unit of the function it sits in. |
| `detection::groups::duplicate_group` | `DuplicateGroup`, exact grouping, and the statistics computed over the groups. |
| `detection::findings` | `Findings`, the four kinds of group a run finds -- exact and near, over whole units and within them -- set aside by the ignore file and the baseline, and counted, as one. |
| `detection::near_duplicate::near_duplicate_finder` | Candidate filtering and transitive closure into groups. |
| `detection::near_duplicate::pair_scanner` | Which pairs are worth scoring, and their scores. |
| `detection::near_duplicate::similarity` | The Dice score between two normalised trees. |
| `detection::near_duplicate::union_find` | Disjoint-set forest turning similar-pairs into groups. |
| `detection::near_duplicate::similarity_pair` | One scored pair, and the ordered key a symmetric lookup needs. |
| `detection::suppression::ignore_entry` | One duplicate somebody decided should stay, with their reason. |
| `detection::suppression::ignore_file` | The ignore file: add, prune, filter, and where it lives. |
| `detection::suppression::ignore_file_reader` | `IgnoreFileReader`, built with the store: loads the ignore file; an absent one is empty, an unreadable one an error. |
| `detection::suppression::ignore_file_writer` | `IgnoreFileWriter`, built with the store: saves the ignore file, and removes it when it records nothing. |
| `detection::suppression::baseline_kind` | Which of the four group sets an entry was recorded from. |
| `detection::suppression::baseline_entry` | One recorded group: kind, fingerprint, member count, names. |
| `detection::suppression::baseline_file` | The file itself -- its entries, what it admits, and where it lives. |
| `detection::suppression::baseline_file_reader` | `BaselineFileReader`, built with the store: loads a baseline, refusing one that is missing, unreadable or in another format. |
| `detection::suppression::baseline_file_writer` | `BaselineFileWriter`, built with the store: saves a baseline, naming it when the store refuses. |
| `detection::suppression::baseline_filter` | Keeps the groups the baseline does not already account for. |
| `input::threshold` | `Threshold`, a proportion that cannot be built out of range. |
| `input::config` | `Config`: what a run is configured with, range-checked. |
| `input::config_reader` | `ConfigReader`, built with a `ConfigSource`: the manifest's metadata first, `dry4rust.toml` over it, a file that is not there stating nothing. |
| `input::file_config` | What `dry4rust.toml` and `[package.metadata.dry4rust]` may state, a `with_` step per field. |
| `input::analysis_config` | The two floors a language analyzer needs, and nothing else. |
| `detection::analysis` | `Analysis`, what a run returns, `Analysis::analyze` and `Analysis::analyze_units` -- the pipeline as one call -- and `Analysis::record_baseline`, the baseline of everything it found. |
| `cli::cli_error` | `CliError` and the exit code each variant maps to. |
| `cli::command` | The commands, as the core dispatches them. |
| `cli::command_outcome` | What a command produced: the text to print, the verdict that sets the exit code once it is printed, and the analysis's warnings. |
| `cli::cli_overrides` | What the command line said, applied over what the files said. |
| `cli::ports` | `Ports`, the four storage ports a run is composed with, handed over in one piece. |
| `cli::analysis_output` | One run's config and result, produced together: scan, load the suppressions, analyse. |
| `cli::*_command` | One struct per subcommand, each with a single `run`. |
| `cli::checking` | `Ceiling`, `CheckThresholds`, `StaleReport` -- what `check` and `cleanup` measure with. |
| `command_dispatcher` | Routes a parsed `Command` to the type that serves it. |
| `cli::output::render_failure` | `RenderFailure`, a reporter's reason for not writing its document. |
| `cli::output::report` | What a full report shows, handed over in one piece. |
| `cli::output::thousands_separated` | A count with a comma between each group of three digits, as the text report states its totals. |
| `cli::output::check_breach` | One exceeded ceiling and the groups behind it. |
| `cli::output::group_section` | One headed section of a text report, and how its groups read. |
| `cli::output::display_path` | `DisplayPath::of`, a file as a reporter shows it: relative to the base when it lies under one. |
| `detection::groups::duplication_stats` | `DuplicationStats`, the counts and percentages a report states. |
| `cli::output::text_reporter` | `TextReporter`, the core's implementation of `Reporter`. |

And in `cli/src`, the crate that talks to the machine:

| module | responsibility |
|---|---|
| `invocation::args` | `Args`, the command line and what it means: which root, which command, which overrides, which format. |
| `invocation::cli_command` | `CliCommand`, the subcommands as `clap` sees them, and the core's `Command` each one is. |
| `invocation::output_format` | Text or JSON, and the reporter each builds. |
| `invocation::entry_point` | `EntryPoint`, the composition root: the adapters in `Ports`, the dispatch, and the only printing. |
| `system::walkdir_source_tree` | `WalkdirSourceTree`, the walk on disk, asking the scanner per directory and per file. |
| `system::toml_config_source` | `TomlConfigSource`, the two configuration files read as TOML. |
| `system::toml_ignore_store`, `ignore_document`, `ignore_entry_record` | The ignore file on disk, in TOML, over records of its own. |
| `system::json_baseline_store`, `baseline_document`, `baseline_entry_record` | A baseline on disk, in JSON, over records of its own; the kind a serde mirror of the core's enum, private in the entry record. |
| `system::json_reporter` | `JsonReporter`, the JSON implementation of `Reporter`. |
| `system::disk_file` | `DiskFile`, one file read, written or removed, with what the platform says as a `StorageFailure`. |
| `system::portable_path` | `PortablePath`, a platform path or pattern as the core's, `\` read as `/` on Windows; a path still shows as given. |

## Data model

`CodeUnit` is what the pipeline carries:

```rust
pub struct CodeUnit {
    pub kind: CodeUnitKind,       // Function, Method, TraitImplBlock, Closure, IfBranch, MatchArm, LoopBody, Block
    pub name: String,
    pub file: SourcePath,
    pub line_start: usize,
    pub line_end: usize,
    pub signature: NormalizedNode,
    pub body: NormalizedNode,
    pub fingerprint: Fingerprint,
    pub node_count: usize,
    pub parent_name: Option<String>,   // set for sub-function units
    pub is_test: bool,
}
```

`NormalizedNode` is a `NodeKind` plus children. It is the only thing compared;
the original source is kept only as line numbers, for reporting.

`DuplicateGroup` is a fingerprint, its members, and a similarity -- `1.0` for
exact groups, the weakest pair's score for near ones.

## Normalisation is the whole idea

Two functions are the same duplicate if they normalise to the same tree. What
normalisation erases decides what counts as a duplicate, so the rules are the
tool's actual opinion:

- **Identifiers** become positional placeholders, so `foo(x)` and `bar(y)`
  agree.
- **Literals** are erased but their type is kept, so `42` and `99` agree while
  `42` and `"42"` do not.
- **Types** become positional placeholders within a context.
- **Control flow** is preserved exactly. An `if` is never an `unwrap_or`.
- **Macros** become opaque nodes keyed by name. Two `println!` calls agree
  with each other and with nothing else.

Placeholders are positional, which means they only mean anything relative to
one `NormalizationContext`. `PlaceholderReindexer` re-bases a sub-tree so an
extracted fragment can be compared against another extracted fragment.

## CLI layer

`cli`'s `main` is one call: it hands `argv` to `EntryPoint::run` and
returns the `ExitCode` that comes back. `Args` maps the arguments to a run --
which root, which command, which overrides, which format -- and `EntryPoint`
composes it: the analyzer, the root as a `SourcePath`, the reporter `--format`
names, and the four adapters in `Ports`. The core's `CommandDispatcher` splits
the two commands that touch only the ignore file from the five that need an
analysis first, runs the analysis once, and hands the result and that reporter
to the command struct that serves it.

Each command is a type with a constructor and a single `run`, returning a
`CommandOutcome` -- the text it means to print and the verdict that sets the
exit code -- rather than printing, so each is driven directly against
in-memory fakes in tests and its output read back. `EntryPoint` is the one
place that writes: the analysis's warnings to stderr, then the text to
stdout, and only then does it act on the verdict, which is how `check` prints
its report and still exits 1. `baseline` is the one command dispatched through
`AnalysisOutput::produce_ignoring_baseline`: a recording that judged against
the previous recording would hold only what had been added since, and the
second run would empty the file.

## Related

- [FORMULA.md](FORMULA.md) -- the scoring, precisely
- [ADRs/](ADRs/README.md) -- why the load-bearing pieces are shaped this way
- [OPEN_POINTS.md](OPEN_POINTS.md) -- where the model is known to be thin
