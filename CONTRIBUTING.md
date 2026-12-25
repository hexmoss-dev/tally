# Contributing

Bugs and ideas go to the [issue tracker](https://github.com/hexmoss-dev/tally/issues).

Before a change goes in:

- `just check` and `just test` pass. CI runs both, along with `rpmlint` on the Fedora spec and `cargo deny check` on dependencies, for every push and pull request.
- Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/): `fix:`, `feat:`, `perf:`, `docs:`, and so on, with a subject that says what changed for someone using Tally.
- Every string the user sees goes through `tr!` backed by Fluent catalogs in `locale/<lang>/tally.ftl`. `just test` checks catalog parity and variable sets across languages, so a change that adds strings brings their translations along.
- Behavior described in `docs/` changes with the code that implements it.

## Where things are

    src/main.rs           entry point, application metadata, message type, and root state
    src/i18n.rs           Fluent catalog loading and the tr! macro
    src/decimal.rs        exact base-10 decimal arithmetic, rounding, and formatting
    src/expr.rs           expression tokenizer, parser, evaluator, and display formatter
    src/calculator.rs     interactive calculator state machine, editing, and history
    src/view.rs           window body, toolbar actions, menu, keyboard, and shortcuts
    src/ui.rs             top-level calculator page composition
    src/ui/display.rs     expression, readout, and live preview display card
    src/ui/keypad.rs      tactile keypad grid and utility row
    src/ui/history.rs     calculation history sidebar and empty state
    src/tests.rs          end-to-end UI tests through AppDriver
    tests/catalog.rs      Fluent catalog key, variable, and plural parity checks

Tally runs on `meridian-toolkit` with all arithmetic implemented in standard Rust without external numeric crates.

## Running

    just run            # debug build, uninstalled, with translations and icons from this tree
    just check          # rustfmt, clippy -D warnings, desktop and metainfo validation
    just test           # unit, UI, and catalog parity tests
    just deny           # advisories, licenses, and sources of dependencies
    just build          # release build
    just clean          # remove build artifacts

Warnings go to stderr; set `RUST_LOG=debug` for verbose logging.

## Localization

User-visible strings go through `tr!` from `src/i18n.rs`, backed by `meridian-i18n` and the Fluent catalogs in `locale/<lang>/tally.ftl`. English (`locale/en-US/tally.ftl`) is compiled into the binary as the fallback; other languages are loaded at runtime from `locale/<lang>/tally.ftl` under the XDG data folders. Pass dynamic values as named variables (`tr!("history-reuse", result = result, expression = expr)`) so translations can reorder them, and pass numeric counts directly so Fluent selects plural forms. Desktop entry and AppStream metadata translations live inline in `data/org.hexmoss.Tally.desktop` and `data/org.hexmoss.Tally.metainfo.xml`.
