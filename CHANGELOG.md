# Changes

## 0.4.0

**See what your robot did**

- `bearhug draw file.bear` shows every test as a chart over time, right in the terminal:
  what each sensor read, what each motor got, what the program said, and which rule
  stopped what. `-o test.svg` makes a picture of it.
- `bearhug draw run.rec` does the same with a recorded run of a real robot. It needs
  only the recording, which now keeps the units, the rules and what was printed.
  Recordings from before still play and can be drawn.

**Mistakes that fix themselves**

- `bearhug fix file.bear` makes the changes that are sure to be the right ones, and prints
  each of them: a typo in a name, `==` for `=`, `let` for `var`, a missing `.copy()`, a speed
  that has to be limited. It never guesses a unit, a limit or a rule.
- The same changes are behind the light bulb in your editor, in `--json` as `edit`, and
  behind a button in the playground.

**Two more classics**

- `sleep(-1s)` and `within -1s` no longer build.
- `if distance == 30cm` gets a hint: a measured distance is almost never exactly
  30 cm, so that robot drives on.

**For AI agents**

- `bearhug mcp` has an eighth tool, `draw`. An agent that can't see the robot can read the
  chart.

**The website**

- The playground draws Hugbert's tests. Change his rules and watch the lines move.

Before this went out, 55,000 programs with random mistakes went through `fix` and `draw`.
`fix` mended 6,130 of them, and every one of those builds.

## 0.3.0

**A new mistake, D047: a line that does nothing**

- `speed == 0m/s` where `speed = 0m/s` was meant used to build without a word, and
  the robot went on. Now it doesn't build, and the message says what to write.
  The same goes for `x + 1`, `xs[0]`, a function without its `()` and a
  `Speed.clamp(...)` whose answer nobody keeps. Where you do mean it, write
  `let _ = ...`.

**Another one, D048: a question with one answer**

- `if v > 5m/s { stop() }` where `v` can't go above 1 m/s is a stop that never
  comes, and `when v <= 1m/s` is a rule that never says no. Bearhug knows the limits,
  so it knows the answer, and neither builds.

**Worth a look**

- `check`, `hug` and your editor point at what builds and still looks odd: a reading
  that nobody uses, a test without an `assert`, the same question twice, two ways that
  do the same, a loop that is slower than the time it gets. `check` ends with "no
  mistakes, 1 to look at". None of it stops a build.

**In your own repository**

- `uses: bearhuglang/Bearhug@main` in a GitHub workflow hugs every program in the
  repository and puts each mistake next to its line.

**Hugbert**

- `examples/hugbert.bear` is the program of our first robot. He drives up to you,
  asks, hugs while you press the heart on his chest, and lets go when you do.
  `bearhug run examples/hugbert.bear examples/hugbert.c` runs it with no robot.

**The website**

- You can hold Hugbert's heart and see his rules at work.
- The token has a panel to click through: where the fees go, what it's for, Hugbert
  and the numbers.
- The playground copies a link to your program. The program is inside the link,
  so it goes to nobody but the people you send it to.

**Fixed**

- `s = break` and `list.push(return)` made C code that didn't compile when `s` or
  the list held text or another larger value.
- A check in a value that nobody kept, such as the index in `xs[9] * 2`, ran in the
  playground and not in the built program.
- A mistake in a block inside brackets could make the line after it look like a
  part of the same expression.

These came up by throwing 230,000 programs with random mistakes at the compiler. The
formatter got 37,000 programs with a shaken-up layout, and broke none of them.

## 0.2.0

**Hugs that somebody else can check**

- `bearhug hug dock.bear --save` writes a record of the hug, `dock.hug`: the
  fingerprint of the code and what came out of its tests.
- `bearhug verify dock.hug` does it all again and says if the record is true. It
  finds a program that was changed, down to one space, and a record that somebody
  made better than it was.
- `bearhug hug` names the rules that no test has made stop their motor.

**Downloads**

- There is one for Intel Macs now.

**Fixed**

- Building bearhug on Vercel: the website is in `site/`, and `vercel.json` says so.

## 0.1.0

The first release.

**Before the robot moves**

- Units and limits are part of a type, so `winch(250N)` on a 200 N winch doesn't
  build, and neither does `2m + 4s`.
- A motor says how far it can go, when it may run and what its safe value is.
  Without all three the program doesn't build.
- `machine` tries every order of events, and shows the steps to anything that must
  never happen.
- Points know which frame they are in.

**While it runs**

- The rules of a motor are checked every 5 ms, whatever the rest of the program
  does. The motor gets its `off` value when the program ends, crashes or hangs.
- `--record` keeps what the program saw, and `bearhug replay` plays it again.

**Commands**

- `bearhug hug` does everything at once: mistakes, tests, broken sensors, motors,
  and a fingerprint of the code. With a folder, for every program in it.
- `bearhug new` makes a robot that works already.
- `bearhug explain` says what each of the 80 mistakes means, with a program that
  has it and one that doesn't.
- `lib`, `ros2`, `sim` and `mcu` put a program into Python, C, C++, ROS 2, a
  simulator or a microcontroller.
- `lsp` is for editors, and `mcp` is for AI agents.

**Downloads**

- Ready to run on Linux (x86 and ARM), macOS (Apple silicon) and Windows, with a
  SHA-256 for each file that the installers check.
- `bearhug.wasm`, the whole compiler for a browser.
