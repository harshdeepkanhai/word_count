# 2026-07-01

Project: `word_count` — a word-frequency counter in Rust (Project3.md).
Journey: from a broken function stub to production-grade, O(n) top-K code.

---

## Core language & ownership

- **`&str` vs `String`**: `String` owns heap data; `&str` is a borrowed view (pointer + length, `Copy`). Choose owned when the data must outlive its source; choose borrowed for speed when it won't.
- **Tail expressions**: the last line of a function with **no semicolon** is the return value. No `return` keyword needed.
- **Dereferencing (`*`)**: `.or_insert(0)` returns `&mut u32`. You must `*` to reach the value before `+= 1`.
- **`mut`**: bindings are immutable by default. A collection you mutate (insert/sort) needs `let mut`.

## HashMap & the Counter pattern

- Build a frequency map with the **entry API**:
  ```rust
  *counts.entry(key).or_insert(0) += 1;
  ```
- The **key type must match your data** to avoid allocation:
  - `HashMap<String, _>` forces `word.to_string()` on every word → a heap allocation each time (even for repeats).
  - `HashMap<&str, _>` lets keys **borrow into the source text** → **zero allocations**.
- A HashMap has **no order** — pour it into a `Vec` before sorting: `map.into_iter().collect()`.

## Lifetimes

- **Elision rule**: one input reference → its lifetime flows to all output references. So `fn word_count(text: &str) -> HashMap<&str, u32>` needs **no explicit `'a`** — the compiler infers it.
- A borrowing map is **tethered**: it cannot outlive the text its keys point into. The borrow checker enforces this at compile time.

## Sorting

- `sort_by` is stable (preserves equal-element order) but slower; `sort_unstable_by` is **faster** with no stability guarantee.
- **Deterministic tie-breaking** with `Ordering::then`:
  ```rust
  |a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0))
  ```
  Count **descending** (`b` vs `a`), then word **ascending** (`a` vs `b`) — note the direction flip.
- **Top-K without full sort** — `select_nth_unstable_by` partitions in **O(n)**, then sort only the front slice (`O(k log k)`):
  ```rust
  let k = pairs.len().min(10);
  if k > 0 {
      pairs.select_nth_unstable_by(k - 1, cmp);
      pairs[..k].sort_unstable_by(cmp);
  }
  ```

## CLI, files & errors

- **CLI args**: `std::env::args().nth(1)` — index 0 is the program name, so the first real arg is `nth(1)`. Returns an `Option`.
- **Read a file**: `std::fs::read_to_string(path)` returns a `Result<String, io::Error>`.
- **`main` returning `Result`**: `fn main() -> std::io::Result<()>` unlocks the `?` operator; end with `Ok(())`.
- **Graceful failure** instead of `.unwrap()` panic:
  ```rust
  let Some(filename) = env::args().nth(1) else {
      eprintln!("Usage: word_count <filename>");
      process::exit(1);
  };
  ```
- `eprintln!` writes to **stderr** (errors), `println!` to **stdout** (data) — keep them separate so piped output stays clean.
- `process::exit(1)` returns the **never type `!`** — it diverges, satisfying any branch, and signals honest failure with a non-zero code.

## Traps & gotchas hit along the way

- **`?` needs a compatible return type** — can't use it in a `fn main() -> ()`.
- **`Result`/`Option` must be unwrapped** before use — passing `&Result` where `&str` is expected fails.
- **Tuple patterns need parens**: `for (word, count) in ...`, not `for word, count in ...`.
- **`.cmp()` takes a reference**: `b.1.cmp(&a.1)`, not `b.1.cmp(a.1)`.
- **`usize` underflow**: `k - 1` when `k == 0` wraps to a huge number → panic. Guard with `if k > 0` first.
- **Iterating a slice by value fails**: `for x in pairs[..k]` (unsized) → borrow it: `&pairs[..k]`.
- **Partition ≠ sort**: after `select_nth_unstable_by`, the front slice is the right *set* but unordered — sort it separately.
- **Closure inference doesn't flow backward**: a `let`-bound closure needs explicit param types (`|a: &(&str, u32), b: &(&str, u32)|`), unlike an inline one whose types come from the call site.
- **Non-capturing closures are `Copy`**: `cmp` can be passed to two calls without a move error.
- **Idiomatic `if`**: no parentheses around the condition — `if k > 0`, not `if (k > 0)`.

## Style / discipline

- **DRY**: bind a repeated comparator once (`let cmp = ...`) and reuse it.
- **Zero warnings** is the standard — a warning is a whisper worth silencing.
- **Determinism**: same input → same output, always (tie-break to remove HashMap randomness).

---

## Still to explore (next arcs)

- Strip punctuation so `fox,` and `fox` count as the same word (`char::is_alphanumeric` / `trim_matches`).
- Named `fn compare(...) -> Ordering` as an alternative to an annotated closure.
- Case-insensitive counting (`to_lowercase`).
