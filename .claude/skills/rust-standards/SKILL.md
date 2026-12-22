---
name: rust-standards
description: Rust coding standards. Use when writing, reviewing or refactoring Rust code.
---

# Rust coding style

## Files and modules

- One type per file. The file is named after the type, and holds the
  free functions that exist only for that type. Constants go in the
  constants module (see *Values*).
- A type with nothing serving it may instead have a module directory
  named after it, with the type in the directory's `mod.rs`
  (`src/reserved/mod.rs`). Both are allowed; never flag either.
- A type with items that exist only to serve it (its builder, its
  `Result` alias) gets a module directory named after it. The type
  lives in the directory's `mod.rs`, and each serving item in a file of
  its own beside it. `src/error/` is one (see *Errors*), and so is every
  parsed type (see *Parse, don't validate*).
- Other related types go in a module directory whose `mod.rs` holds only
  the module's docs, its `mod` declarations and its re-exports. Inside
  it, a type with nothing serving it is a plain file or a subdirectory,
  and a type with a builder is a subdirectory: `src/layout/` holds
  `data_root.rs`, `state_root.rs`, `runtime_root.rs` and `path/`.
- A type is named for what it is inside its own module: `layout/path/`
  holds `Path`, and `ready/status.rs` holds `Status`. Where that name
  would be unclear at the crate root, the module that re-exports it
  renames it (`Path as LayoutPath`, `Status as ReadyStatus`). A name
  that is already clear keeps it (`DataRoot`, `AcceptAck`).
- A `mod.rs`, and the crate root, has up to three sections after its
  `#![…]` attributes and `//!` docs, in this order: its `mod`
  declarations; its re-exports (`pub use`, `pub(crate) use`); its `use`
  imports and its items. A section with nothing in it is left out, and
  this separator line goes between each section and the next:

  ```rust
  // -------------------------------------------------------------------------- //
  ```

- Helpers shared inside the crate go in `src/utils/`, declared
  `pub(crate) mod utils;` in the crate root. Each helper has a file of
  its own, and `utils/mod.rs` re-exports it with `pub(crate) use`.
- Modules are split by concern, and files stay small. `main.rs` stays
  thin: module declarations, re-exports, argument parsing, config
  loading and dispatch. When a module does more than its name promises,
  the extra logic moves into a module of its own.
- Several binaries in one crate go in `src/bin/`.

## Imports

- No glob imports (`use foo::*`), anywhere, tests and firmware included.
- No `super::` or `self::` paths. Internal imports start at `crate::`.
- One `use` statement per source crate, with every item from that crate
  in nested braces:
  `use crate::{clock::Clocks, gpio::{Input, Pin}};`
- Order: `crate::`, a blank line, workspace crates, a blank line, then
  `std` and the other external crates.
- Re-exports are not imports: a `mod.rs` holds its `pub use` statement
  and its `use crate::{…}` statement in separate sections (see *Files
  and modules*).

## Visibility

- Default to `pub(crate)`. Use `pub` only for a crate's real API.
- Nothing is made public just so tests, validation or debugging can
  reach it.
- Shape the public API with `pub use` re-exports. The crate root has
  one `pub use crate::{…};` statement, and it is the crate's whole
  public API.

## Ownership and borrowing

- Borrow (`&T`) rather than `.clone()`.
- Accept `&[T]`, not `&Vec<T>`, and `&str`, not `&String`.
- Use `Cow<'a, T>` when ownership is only sometimes needed.
- Shared ownership: `Arc<T>` across threads, `Rc<T>` on one thread.
- Interior mutability: `RefCell<T>` on one thread, `Mutex<T>` across
  threads, `RwLock<T>` when reads far outnumber writes.
- Implement `Copy` for small, simple types. Keep `Clone` explicit where
  copying costs something.
- Move large values instead of copying them; `Box` them if moves are
  expensive.
- Rely on lifetime elision. Write lifetimes only where the compiler
  needs them.

## Errors

- No `unwrap()`, `expect()` or `panic!` outside tests. The workspace
  lints deny `unwrap_used`, `expect_used`, `panic` and `unused_must_use`,
  and `clippy.toml` sets `allow-unwrap-in-tests = true`.
- Never use `anyhow`, anywhere. Binaries use their own error enum too.
- Every crate, binary or library, has its own error enum, built with
  `thiserror` and the `error-location` crate. Both are declared in
  `[workspace.dependencies]` and used with `{ workspace = true }`:

  ```toml
  [workspace.dependencies]
  error-location        = { version = "0.1.0" }
  thiserror             = { version = "2.0.21" }
  ```

- The enum lives in `src/error/mod.rs`, and the crate's `Result<T>`
  alias in `src/error/result.rs`. Nothing else goes in `src/error/`.
- Every variant has exactly two fields, `message: String` and
  `location: ErrorLocation`, and the Display format
  `"[<Variant> Error]: {message} {location}"`, so `Io` prints
  `[Io Error]: ...`. Name each variant after the kind of failure it
  reports. Never add `#[from]` or `#[source]` fields: the source error
  goes into the message instead.
- Each variant has one constructor, named after the variant in
  snake_case, that is `#[track_caller]` and `pub(crate)`, takes the
  message, and records the caller's location. Code never builds a
  variant directly; it calls the constructor, so every error reports
  where it was raised.
- The enum, its variants, its constructors and the `Result` alias need
  no doc comments: their names and the rules above say what they are
  (see *Comments and docs*).

  `src/error/mod.rs`:

  ```rust
  pub(crate) mod result;

  // -------------------------------------------------------------------------- //

  use error_location::ErrorLocation;

  #[derive(Debug, thiserror::Error)]
  pub enum Error {
      #[error("[Io Error]: {message} {location}")]
      Io {
          message: String,
          location: ErrorLocation,
      },
  }

  impl Error {
      #[track_caller]
      pub(crate) fn io(message: String) -> Self {
          Self::Io {
              message,
              location: ErrorLocation::from(std::panic::Location::caller()),
          }
      }
  }
  ```

  `src/error/result.rs`:

  ```rust
  pub type Result<T> = std::result::Result<T, crate::error::Error>;
  ```

- The crate root (`main.rs` or `lib.rs`) re-exports both, prefixed
  with the crate's own name in PascalCase, and the rest of the crate
  uses those names. The crate's own name leaves out any prefix that
  every crate in the workspace shares: `rsf-core` gives `CoreError`
  and `CoreResult`. For a crate named `wip`, the root's `pub use` has

  ```rust
  pub use crate::{
      error::{Error as WipError, result::Result as WipResult},
      // …the rest of the crate's public API
  };
  ```

  and other modules import them with `use crate::{WipError, WipResult};`.

- External errors are converted where they occur, with `map_err` and
  the constructor, then propagated with `?`. The message is
  `failed to <operation>: {e}`, naming the operation and the failing
  path, offset or input, followed by the source error's Display:

  ```rust
  let dir = env::current_dir()
      .map_err(|e| WipError::io(format!("failed to read the current directory: {e}")))?;
  ```

  Helpers never take a hand-written "context" string: the location is
  recorded automatically.
- `main` returns `ExitCode` and calls `fn run() -> WipResult<()>`. On
  an error it prints it with `eprintln!("{e}")` (Display, not Debug)
  and returns `ExitCode::FAILURE`:

  ```rust
  fn main() -> ExitCode {
      match run() {
          Ok(()) => ExitCode::SUCCESS,
          Err(e) => {
              eprintln!("{e}");
              ExitCode::FAILURE
          }
      }
  }
  ```

- Error messages start in lowercase and have no trailing punctuation.
- Never ignore an error silently.

## Values

- No magic values. A number or string that carries meaning is a named
  `SCREAMING_SNAKE` constant, a config value, or a type. A bare literal
  is fine only when it carries no hidden meaning (`0` as a start index).
- Every constant goes in one module, `src/constants/mod.rs`, declared
  `mod constants;` in the crate root, never in the file of the type
  that uses it. The exception is a constant built from a type's own
  private items, which stays with that type as a private associated
  constant: a builder's rule constants point at its private functions
  (see *Parse, don't validate*).
- Constants are internal to the crate. One becomes public API only when
  code outside the crate needs it, and then the crate root's `pub use`
  re-exports it.
- A value someone might change between runs (a rate, a period, a count,
  a port, a seed, a path) goes in a toml file the code reads, never in
  code. A fixed fact stays in code as a named constant, with a comment
  saying where it comes from.
- No `as` casts to paper over a conversion. `From` is only for
  widenings that lose nothing on any target. Convert `usize` to `u32`
  with `u32::try_from` and a real error, and do arithmetic that mixes
  types in `u64` via `u64::from`.
- Handle integer overflow explicitly: `checked_`, `saturating_`,
  `wrapping_` or `overflowing_`.
- Never compare floats with `==`. Compare within a tolerance, and order
  them with `total_cmp`.
- Bound values with `clamp` and saturating arithmetic.
- Use the `NonZero*` types where zero is not allowed.
- Use `const` for an inlined value and `static` for one instance with
  an address. Make functions `const fn` where they can run at compile
  time, use inline `const { }` blocks for compile-time checks, and
  const generics (`<const N: usize>`) to parameterise over values.

## Parse, don't validate

- Check input once, where it enters the program (arguments, environment,
  config, files, network, FFI), by parsing it into a type that can only
  hold valid values. Code past the boundary takes the parsed type and
  never checks it again.
- Never write a check that leaves the caller holding the raw value
  (`fn is_valid(s: &str) -> bool`, `fn check(s: &str) -> Result<()>`).
  Parse into a type instead.
- Every parsed type is made by a builder, and the builder's `build()` is
  the only code that validates it:
  - `Type::builder()` returns the type's builder, a struct named
    `Builder` in `builder.rs`, with every field unset.
  - Setters take raw values, store them unchecked and return `Self`. The
    builder struct is `#[must_use]`.
  - `build(self) -> WipResult<Type>` checks every invariant: each
    required field is set, each field is valid, and the fields agree
    with each other.
  - `build()` reads as a list of calls, one for each value it produces,
    to private associated functions named `get_valid_<value>`. Each
    takes the raw field (usually the `Option`), or the raw fields that
    together make one value, and any checked value its checks depend
    on, runs every check for that value and returns the checked value.
    `build()` then assembles the type from the checked values. A
    `get_valid_` function may hand part of its work to further private
    helpers.
  - When several values share the same checks, the checks are written
    once, as a checker in `src/utils/`. The builder holds one rule
    constant per value, a private associated constant, and `build()`
    calls the checker on each:
    `let app_name = Self::APP_NAME_RULE.check(self.app_name)?;`. The
    functions a rule points at are private associated functions of the
    builder too.
  - The type gets a module directory named after it: the type in
    `mod.rs`, the builder in `builder.rs` beside it. The type's
    fields are private, and a child module can see its parent's private
    items, so the builder is the only other code that can set them.
  - The `builder` module and the builder's re-export are only as
    visible as the path to the builder's name needs:
    - A builder that is not part of the API stays private: the type's
      `mod.rs` has `mod builder;` and a private `use` of `Builder`.
    - A builder that is part of the API is renamed `<Type>Builder`
      once, where it gets its public name. That is usually the type's
      own `mod.rs` (`mod builder;` and
      `pub use …::Builder as AcceptAckBuilder;`). When a module further
      up names it instead, `builder` is made `pub(crate) mod` or
      `pub mod`, just enough for that module to reach it.
- `FromStr`, `TryFrom` and `#[serde(try_from = "Raw")]` are thin
  adapters. They only turn the input into the builder's raw parts, then
  return what `build()` returns. Every rule about the values lives in
  `build()`.
- Once built, a value is trusted everywhere and never changes. Its
  fields are private, and it has no other constructor, no setter, no
  `DerefMut` and no `&mut` access to its fields. To change one, build a
  new one.
- Signatures demand the parsed type: take `Email`, `NonZeroU16` or
  `NonEmpty<T>`, not `&str`, `u16` or `Vec<T>`. Strengthen the argument
  rather than weaken the result: `fn first(v: &NonEmpty<T>) -> &T`, not
  `fn first(v: &[T]) -> Option<&T>`.
- Make invalid states unrepresentable: an enum, not flags and `Option`s
  that can disagree; typestate for a state machine.
- Prefer the standard library's parsed types where they fit: `NonZero*`,
  `IpAddr`, `SocketAddr`, `Duration`, `PathBuf`.
- Parse all of an input before acting on any of it, so a bad value late
  in the input can't leave work half done.

`src/port_range/mod.rs`:

```rust
mod builder;

// -------------------------------------------------------------------------- //

use crate::port_range::builder::Builder;

/// An inclusive range of ports whose first port is not above its last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PortRange {
    first: u16,
    last: u16,
}

impl PortRange {
    pub(crate) fn builder() -> Builder {
        Builder::default()
    }

    pub(crate) const fn first(self) -> u16 {
        self.first
    }

    pub(crate) const fn last(self) -> u16 {
        self.last
    }
}
```

`src/port_range/builder.rs`:

```rust
use crate::{WipError, WipResult, port_range::PortRange};

#[must_use]
#[derive(Debug, Default)]
pub(crate) struct Builder {
    first: Option<u16>,
    last: Option<u16>,
}

impl Builder {
    pub(crate) const fn first(mut self, port: u16) -> Self {
        self.first = Some(port);
        self
    }

    pub(crate) const fn last(mut self, port: u16) -> Self {
        self.last = Some(port);
        self
    }

    pub(crate) fn build(self) -> WipResult<PortRange> {
        let first = Self::get_valid_first(self.first)?;
        let last = Self::get_valid_last(self.last, first)?;

        Ok(PortRange { first, last })
    }

    fn get_valid_first(first: Option<u16>) -> WipResult<u16> {
        first.ok_or_else(|| WipError::parse("port range has no first port".to_owned()))
    }

    fn get_valid_last(last: Option<u16>, first: u16) -> WipResult<u16> {
        let last = last.ok_or_else(|| WipError::parse("port range has no last port".to_owned()))?;
        if first > last {
            return Err(WipError::parse(format!(
                "invalid port range {first}-{last}: first port is above the last"
            )));
        }

        Ok(last)
    }
}
```

Everything past the boundary takes `PortRange`, never two `u16`s.

## Types and API design

- Wrap IDs and other look-alike values in newtypes (`UserId(u64)`), so
  they can't be mixed up. Builders make them (see *Parse, don't
  validate*).
- Use enums for mutually exclusive states, and the typestate pattern to
  enforce a state machine at compile time.
- `Option<T>` for a value that may be absent, `Result<T, E>` for an
  operation that can fail, `!` for a function that never returns.
- No stringly typed APIs: use enums, newtypes or parsed types.
- Use `PhantomData` to express a type relationship at no runtime cost,
  and `#[repr(transparent)]` for newtypes that cross an FFI boundary.
- Implement `Deref`/`DerefMut` only for smart pointers and transparent
  wrappers.
- `Display` is for users, `Debug` for diagnostics; never swap them.
  Numeric newtypes implement `LowerHex`, `UpperHex`, `Octal` and
  `Binary`.
- Mark types and functions `#[must_use]` when ignoring the result is
  likely a bug.
- Use `#[non_exhaustive]` on public enums and structs that may grow.
- Implement `From`, never `Into` (error conversions excepted: those use
  `map_err`, see *Errors*). Accept `impl Into<T>` for flexible inputs
  and `impl AsRef<T>` / `impl AsMut<T>` when you only borrow.
- Implement `TryFrom` for fallible conversions and `FromStr` for
  parsing from a string. For a parsed type, both go through its builder.
- Implement `Default` where a sensible default exists, and the standard
  traits (`Debug`, `Clone`, `PartialEq`, …) on public types.
- Collection types implement `FromIterator`, `Extend`, and
  `IntoIterator` for all three reference forms.
- Overload operators only where the meaning is natural.
- Sealed traits stop outside implementations; extension traits add
  methods to outside types.
- Library crates make serde an optional feature.
- Don't over-abstract with generics, and don't use `Box<dyn Trait>`
  where `impl Trait` works.

## Traits and generics

- An associated type when each impl has exactly one output; a generic
  parameter when a type can implement the trait for many inputs.
- Blanket impls (`impl<T: Bound> Trait for T`) give behaviour to every
  type with the bound.
- Respect the orphan rule: wrap a foreign type in a newtype to give it
  a foreign trait.
- Define a trait by a few required methods plus defaulted ones built on
  them.
- Choose static (`impl Trait`, generics) or dynamic (`dyn Trait`)
  dispatch on purpose, and keep a trait object-safe when it is used as
  `dyn`.
- Put trait bounds only where needed, in `where` clauses.

## Pattern matching and closures

- `let … else` for early-return extraction, `matches!()` for boolean
  pattern tests, `if let` chains to combine bindings and conditions,
  `@` bindings to capture a value while matching it.
- Match your own enums exhaustively; no catch-all `_` that hides a new
  variant.
- A callback asks for the least restrictive `Fn` trait it needs.
- Return closures as `impl Fn…`, not `Box<dyn Fn>`. Accept `impl Fn`
  for hot callbacks, `&dyn Fn` / `Box<dyn Fn>` to cut code size or to
  store them.
- Use `move` for closures that outlive their scope; clone first to keep
  the original. Capture only what the closure uses.

## Collections

- Default to `Vec`. `VecDeque` for a queue, never `LinkedList`.
- `HashMap` for speed, `BTreeMap` for order or ranges, `IndexMap` for
  insertion order.
- `HashSet`/`BTreeSet` for membership and de-duplication, not
  `Vec::contains`.
- `BinaryHeap` for a priority queue.

## Macros

- Use a macro only when a function or generic can't do the job.
- In `macro_rules!`, rely on hygiene, use `$crate` for paths, and
  capture with precise fragment specifiers rather than `:tt`.
- Export declarative macros with `#[macro_export]`. Hide their helper
  items in a `#[doc(hidden)] pub mod __private`.
- Procedural macros live in their own `proc-macro = true` crate, are
  built with `syn`, `quote` and `proc-macro2`, and report errors as
  spanned compile errors, never by panicking.

## Serde

- Match the external names with `#[serde(rename_all = …)]`.
- `#[serde(default)]` for optional and backward-compatible fields;
  `skip_serializing_if` to omit empty ones.
- `#[serde(flatten)]` to inline nested structs or collect extra keys;
  `#[serde(deny_unknown_fields)]` to reject unexpected keys.
- Choose enum tagging on purpose (external, internal, adjacent,
  untagged).
- Customise one field with `with` / `serialize_with` /
  `deserialize_with`; parse while deserialising with
  `#[serde(try_from = "Raw")]`.

## Naming

- `UpperCamelCase` for types, traits, enums and variants; `snake_case`
  for functions, methods, variables and modules; `SCREAMING_SNAKE_CASE`
  for constants and statics.
- Short lifetimes (`'a`, `'de`, `'src`) and single-letter type
  parameters (`T`, `E`, `K`, `V`).
- Conversion prefixes: `as_` is free, `to_` is expensive, `into_`
  consumes.
- No `get_` prefix on simple getters. `is_`, `has_`, `can_`, `should_`
  for booleans. A builder's `get_valid_<value>` functions are not
  getters (see *Parse, don't validate*).
- Iterator methods are `iter()`, `iter_mut()` and `into_iter()`, and
  iterator types are named after the method that makes them.
- Acronyms are words: `HttpServer`, not `HTTPServer`.
- No `-rs` or `-rust` suffix on crate names.

## Memory and performance

- Profile before optimising.
- `with_capacity()` when the size is known. Reuse collections in loops
  (`clear`, `drain`, `clone_from`, `collect_into`); batch insert with
  `extend`.
- `SmallVec` for usually-small collections, `ArrayVec<T, N>` for fixed
  capacity with no heap, `Box<[T]>` for fixed-size heap data,
  `ThinVec<T>` for often-empty collections, compact string types where
  memory is tight.
- Box large enum variants. Use the smallest integer type that fits.
  Guard type sizes with static assertions.
- `mem::take` / `mem::replace` to move a value out of a `&mut` without
  cloning. Know the drop order: fields top to bottom, locals in reverse.
- Avoid `format!()` where a literal works, and never in hot paths;
  `write!()` into an existing buffer instead.
- Zero-copy with slices and `Bytes`; arena allocators for batches.
- Prefer iterators to indexing. Keep them lazy, collect once, and
  avoid `chain` in hot loops.
- Use the entry API for insert-or-update.
- `ahash` / `FxHashMap` when DoS resistance isn't needed.
- Wrap `Read`/`Write` in `BufReader`/`BufWriter` for many small
  operations.
- `#[inline]` for small hot functions; `#[inline(always)]` only where
  profiling proves it. `#[cold]` and `#[inline(never)]` for error paths
  and rarely run code.
- Write hot loops so bounds checks can be eliminated, lay data out for
  the cache, and use portable SIMD for vector work.
- Release builds: LTO, `codegen-units = 1`; PGO and
  `target-cpu=native` where the deployment target is known.

## Unsafe

- A `// SAFETY:` comment above every `unsafe` block and a `# Safety`
  section on every `unsafe fn`.
- Keep `unsafe` blocks as small as the operation that needs them.
- Run `cargo miri test` for every crate with `unsafe` code.
- `MaybeUninit<T>` for uninitialised memory; never
  `mem::uninitialized()` or `mem::zeroed()` for types with validity
  invariants.
- Edition 2024: `unsafe extern { }` with each item marked `safe` or
  `unsafe`, and `#[unsafe(no_mangle)]`, `#[unsafe(export_name = …)]`,
  `#[unsafe(link_section = …)]`.
- Let the compiler derive `Send`/`Sync`; document the invariants when
  implementing them by hand.

## Async and concurrency

- Blocking work runs on its own thread (or `spawn_blocking`). Async work
  runs on tokio. No blocking I/O inside an async task: `tokio::fs`, not
  `std::fs`.
- Configure the tokio runtime for the workload.
- Never hold a `Mutex`/`RwLock` across `.await`; clone `Arc`/`Rc` data
  before an await point.
- `join!` / `try_join!` for independent futures, `select!` to race
  them, with only cancellation-safe futures in `select!` branches.
- Channels: bounded for backpressure, `mpsc` for queues, `broadcast`
  for pub/sub, `watch` for the latest value, `oneshot` for one reply.
- `JoinSet` for a changing set of tasks; `CancellationToken` for
  shutdown.
- Native `async fn` in traits, not `async_trait`; `AsyncFn` bounds
  instead of `F: Fn() -> Fut`.
- rayon's `par_iter()` for CPU-bound data parallelism;
  `std::thread::scope` to borrow stack data across threads.
- The weakest correct `Ordering` on every atomic. `thread_local!` with
  `Cell`/`RefCell`, never `static mut`.

## Logging

- Logging goes through `tracing`, never `println!`.
- Libraries emit through the facade and never install a subscriber.
- Record structured fields, not values formatted into the message.
- Attach context with `#[tracing::instrument]` and spans.
- Use levels on purpose, filtered with `EnvFilter` / `RUST_LOG`.
- Log each error once, with its Display (`{e}`), which already holds the
  source error and the location. Never log secrets or
  personal data.

## Comments and docs

- A comment states the invariant, a rule the reader can check by hand,
  or the reason behind a choice that isn't obvious. It never repeats
  what the code already says.
- A doc comment is written where it tells the reader something the
  name and signature don't: a unit, where a value comes from, what a
  wire value means, or the rule a value keeps, with accepted and
  refused examples. One that only restates the name is left out, so
  crates don't use `#![deny(missing_docs)]`. Module docs use `//!`,
  under the same test.
- A fact taken from a datasheet, manual or specification cites the
  section it comes from.
- Doc examples compile. Examples that need hardware are marked
  `no_run`.
- Sections, where a doc comment is written: `# Examples` with runnable
  code, `# Errors` for fallible functions, `# Panics` where a function
  can panic. `# Safety` on every `unsafe fn` (see *Unsafe*).
- Examples use `?`, not `.unwrap()`, and hide their setup lines with
  `# `.
- Link related items with intra-doc links.
- A published crate fills in its `Cargo.toml` metadata, and can share
  its README with the crate docs through
  `#![doc = include_str!("../README.md")]`.

## Cargo

- Edition 2024, stable toolchain.
- Dependency versions and features are declared once, in the
  workspace's `[workspace.dependencies]`. A member crate uses
  `name = { workspace = true }`, inherits `version` and `edition` from
  `[workspace.package]`, and sets `[lints] workspace = true`. Never put
  a version in a member crate.
- Every new dependency has its licence checked (MIT or Apache-2.0
  unless the owner approves an exception).
- Declare `rust-version` (MSRV) and test it.
- Cargo features are strictly additive.
- `build.rs` stays minimal, deterministic and idempotent.
- Lints, set at the workspace level: deny `clippy::correctness`; warn
  on `clippy::suspicious`, `style`, `complexity` and `perf`; enable
  `clippy::pedantic` and `clippy::nursery` lints selectively;
  `clippy::cargo` for published crates; `unexpected_cfgs` with the
  known cfgs declared.

Release profile settings:

```toml
[profile.release]
opt-level = 3
lto = "fat"
codegen-units = 1
panic = "abort"
strip = true

[profile.bench]
inherits = "release"
debug = true
strip = false

[profile.dev]
opt-level = 0
debug = true

[profile.dev.package."*"]
opt-level = 3  # optimise dependencies in dev builds
```

## Tests

- Unit tests never go inside source files. They live in `src/tests/`,
  wired in by `#[cfg(test)] mod tests;` in the crate root and split
  into files by behaviour.
- Integration tests go in the crate's `tests/` folder.
- Tests go through the crate's own (`pub(crate)`) API.
- Test names follow `given_<setup>_when_<action>_then_<expectation>`,
  and the body is marked with `// given`, `// when` and `// then`.
- Put dependencies behind traits so tests can mock them (`mockall`).
- Clean up test fixtures with RAII (`Drop`).
- `#[tokio::test]` for async tests; `#[should_panic]` to test a panic.
- `proptest` for properties, `insta` for snapshots of complex output,
  `loom` for lock-free and concurrent code.
- `criterion` for benchmarks, with `black_box` around inputs.
- Keep doc examples as doctests.

## Before saying Rust work is done

Run these from each workspace root. Firmware crates need their board
target, so run them from the firmware crate's own folder:

    cargo fmt --all --check
    cargo clippy --workspace --all-targets --no-deps -- -D warnings
    cargo test --workspace
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

Every command must pass with no warnings. `cargo doc` is there because
broken doc links never show up in `cargo check` or `cargo clippy`.
Firmware targets can't run tests, so their tests run on the host. Say
which commands you actually ran: reading the code is not checking it.
