# Working on Bearhug

The compiler is Rust with no dependencies, and what it writes is C. You need
Rust and a C compiler.

```sh
cargo build --release
cargo test --release                  # about eight minutes on two cores
cargo test --release --test hug       # one group, a few seconds
```

## Where things are

| | |
|---|---|
| `src/lexer.rs`, `src/parser.rs` | read a file |
| `src/check.rs`, `src/check/` | find the mistakes |
| `src/machine.rs` | tries every order of events of a `machine` |
| `src/gen.rs`, `src/gen/` | write the C, the ROS 2 package and the simulator module |
| `src/run.rs`, `src/run/` | run a program and its tests inside `bearhug` |
| `src/hug.rs` | `bearhug hug` |
| `runtime/bearhug.h` | goes into every built program: motor rules, time, memory |
| `docs/guide.md` | the whole language. `bearhug guide` prints it |
| `tests/cases/*.txt` | most of the tests: a program, and what has to come out |
| `assets/make` | draws the pictures of the README |
| `site/` | the website. `sh site/build.sh` gets it ready to open, and Vercel does the same |

## Before you send something

- A change to the language comes with a test and a line in the guide.
- A new mistake gets the next free `D` number, and says how to fix it.
- Nothing goes into the README or the guide that wasn't run. If it was only
  tried against a pretend robot, say so.
- Run `bearhug fmt` on `.bear` files. `cargo fmt` isn't used here.
- Keep commits small, and say in a few words what changed: `guide: what a
  setting is`.

Found a mistake in the compiler? Open an
[issue](https://github.com/bearhuglang/Bearhug/issues) with the smallest program
that shows it.
