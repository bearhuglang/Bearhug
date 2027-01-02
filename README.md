<p align="center">
  <img src="assets/hero.gif" alt="A white bear hugs an orange block that says 45 degrees. When the code asks for 400 degrees, he lets go of it." width="100%">
</p>

<p align="center">
  <a href="#get-it"><b>Get it</b></a> &nbsp;&nbsp;
  <a href="docs/guide.md"><b>Guide</b></a> &nbsp;&nbsp;
  <a href="examples"><b>Examples</b></a> &nbsp;&nbsp;
  <a href="https://x.com/bearhuglang"><b>X</b></a>
</p>

<p align="center">
  <a href="https://github.com/bearhuglang/Bearhug/actions/workflows/test.yml"><img src="https://github.com/bearhuglang/Bearhug/actions/workflows/test.yml/badge.svg" alt="Tests"></a>
  <a href="https://github.com/bearhuglang/Bearhug/releases/latest"><img src="https://img.shields.io/github/v/release/bearhuglang/Bearhug?color=ff9f1c&label=release" alt="Newest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-ff9f1c" alt="MIT License"></a>
</p>

An app bug crashes the app. A robot bug crashes the robot.

**Bearhug is a programming language made for robots.** You tell it what your robot
is allowed to do. It reads your code before a motor moves and won't build a
program that breaks those limits. Then it keeps checking while the robot runs.

It's open source, it has no dependencies, and you can try all of it without
owning a robot.

A Bearhug token is coming to [Robinhood Chain](#the-token). It will fund more
development, grants for people who build with Bearhug, and a robot of our own.

- [See it catch a mistake](#see-it-catch-a-mistake)
- [Get it](#get-it)
- [Try it in two minutes](#try-it-in-two-minutes)
- [What it catches](#what-it-catches)
- [Rules that stay on](#rules-that-stay-on)
- [Test without a robot](#test-without-a-robot)
- [See what your robot did](#see-what-your-robot-did)
- [Use it with the code you have](#use-it-with-the-code-you-have)
- [How fast it is](#how-fast-it-is)
- [Where it is today](#where-it-is-today)
- [The token](#the-token)
- [Meet Hugbert](#meet-hugbert)

## See it catch a mistake

<img src="assets/arm.gif" alt="A robot arm follows the angles in the code. At 82 degrees the program doesn't build, and the arm stays where it was." width="100%">

The shoulder of this arm turns 60 degrees each way, so you write that down once:

```
type Shoulder = -60deg..=60deg
type Elbow = -100deg..=100deg

fn pose(s: Shoulder, e: Elbow) {}

fn main() {
    pose(82deg, 40deg)
}
```

Now nobody can ask for more by accident. This program doesn't build, and it says
why:

```
error[D020]: 82deg is outside `Shoulder`, which goes from -60deg to 60deg
```

## Get it

**Mac and Linux**

```sh
curl -fsSL https://raw.githubusercontent.com/bearhuglang/Bearhug/main/install.sh | sh
```

**Windows**, in PowerShell

```powershell
irm https://raw.githubusercontent.com/bearhuglang/Bearhug/main/install.ps1 | iex
```

You also need a C compiler. The installer tells you how to get one if it's
missing. It also checks that the download is the file that was released before it
unpacks anything.

<details>
<summary>Other ways</summary>

**Download it yourself** from the [newest release](https://github.com/bearhuglang/Bearhug/releases/latest):
Windows (x86), Mac (Apple silicon and Intel) and Linux (x86 and ARM), with their checksums.

**Build it** with [Rust](https://rustup.rs):

```sh
git clone https://github.com/bearhuglang/Bearhug
cd Bearhug
cargo install --path .
```
</details>

## Try it in two minutes

**1. Make a robot and drive it.** This makes a small one that works already. It has
no body yet, only [a few lines of C](examples/rover.c) that pretend to be one.

```sh
bearhug new rover
cd rover
bearhug run rover.bear rover.c
```

<img src="assets/rover.gif" alt="A small robot with a bear's head drives up to a wall and stops in front of it, before the line at 20 centimetres." width="100%">

**2. Give it a hug.** One command looks for mistakes, runs the tests, breaks every
sensor on purpose, and lists what each motor may do.

```sh
bearhug hug rover.bear
```

**3. Break something.** Open `rover.bear`, change the `20cm` in the rule to `5cm`,
and hug it again. One of the tests notices that the robot would hit something.

**4. Look at a bigger one.** [dock.bear](examples/dock.bear) is a lift at a loading
dock. This is its hug:

<img src="assets/hug.gif" alt="The output of bearhug hug: no mistakes, 4 tests passed, 20 runs with a broken sensor, and the verdict Hugged." width="100%">

And this is its run, `bearhug run dock.bear dock.c`. On the way up somebody opens
the gate, and the lift stops. The code that does that is one line, and it's not in
the part that moves the lift.

<img src="assets/run.gif" alt="The lift goes up to two metres. On the way to 2.9 metres somebody opens the gate, and the lift stops." width="100%">

## How it works

<img src="assets/how.gif" alt="Write, check, test, build, run." width="100%">

You write a `.bear` file. Bearhug checks it, tests it, and turns it into plain C
that any C compiler can build. The rules you wrote go along into the program, so
they're still there when the robot moves.

## What it catches

These are real messages from the compiler.

| The mistake | What you wrote | What Bearhug says |
|---|---|---|
| A number with no unit | `winch(150)` | expected `Pull`, found `int` |
| Mixed up units | `2m + 4s` | `+` needs the same unit on both sides: left is in `m`, right is in `s` |
| Too much for the machine | `winch(250N)` | 250 N is outside `Pull`, which goes from 0 N to 200 N |
| A reading that could be anything | `winch(lever())` | this value could be outside `Pull` |
| Comparing where you meant to stop | `speed == 0m/s` | this line does nothing: its value isn't used |
| A stop that can never come | `if speed > 5m/s` | this is never true: what is on the left goes from 0 m/s to 1 m/s |
| A camera's position given to the arm | `grab(box)` | expected `point in Base`, found `point in Camera` |
| A motor with no way to stop | no `off` line | what should `saw` do when the program ends or crashes? |
| Two things that must never meet | `never hand_in && closed` | can happen, and here are the steps that lead there |

What builds and still looks odd gets a hint and no error: a reading nobody uses, a
test that checks nothing, the same question twice.

Most messages also say how to fix it, and where there is only one way,
`bearhug fix` does it for you:

```
rover.bear:12: Write one `=`, which gives it the new value
    speed = gap / 2s
rover.bear:14: Limit it with `Speed.clamp(...)`
    drive(Speed.clamp(speed))

2 changes, and no mistakes left
```

Your editor has the same changes behind its light bulb. Each mistake has a number, and
`bearhug explain D020` tells you what it means, with a program that has the mistake
and one that doesn't. All 82 are on [one page](docs/mistakes.md).

## Rules that stay on

Some things go wrong after the program is built. A gate opens, a cable comes
loose, the program crashes. So every motor says three things: how far it can go,
when it may run, and what its safe value is.

```
type Speed = -0.5m/s..=0.5m/s                // how far it can go

sensor fn gate_closed() -> bool
sensor fn height() -> m? fresh 100ms         // older than that is no reading

motor fn lift(v: Speed)
    when v == 0m/s || gate_closed()          // never with the gate open
    when v <= 0m/s || height() < 3m          // never up past the top
    off 0m/s                                 // what it gets when anything ends
```

Leave one out and it doesn't build. While the lift is on, the rules are checked
every 5 milliseconds, whatever the rest of the program is doing. The motor also
gets its `off` value when the program ends, crashes or gets stuck.

<img src="assets/winch.gif" alt="Two winches pull a crate and their sensor is unplugged. The one without rules crashes. The one with Bearhug stops after half a second." width="100%">

<sub>A drawing of what the rules do, not a recording of real winches.</sub>

## Test without a robot

A test says what the sensors read, and then looks at what the motors got. It has
its own clock, so an hour goes by in no time.

```
test "it stops when the gate opens" {
    given gate_closed() = true
    given height() = 1m
    assert lift(0.3m/s)
    given gate_closed() = false
    sleep(10ms)
    assert sent(lift) == 0m/s
}
```

`bearhug test dock.bear --faults` runs every test again with one sensor gone
quiet, frozen or jumping around, and shows you the runs worth a look.

**A hug can be checked by somebody else.** `bearhug hug dock.bear --save` writes a
small record with the fingerprint of the code and what came out of its tests. On
any other computer, `bearhug verify dock.hug` does it all again. It says no when
the code was changed, down to one space, and when the record was.

**Hug every push.** This file in your own repository, `.github/workflows/hug.yml`,
hugs every program in it on GitHub and puts each mistake next to the line that has it:

```yaml
name: hug
on: [push, pull_request]
jobs:
  hug:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - uses: bearhuglang/Bearhug@v0.3.0
```

## See what your robot did

`bearhug draw` turns a test, or a recorded run of the real thing, into a chart: what
every sensor read, what every motor got, what the program said, and which rule
stepped in.

<img src="assets/draw.svg" alt="A chart of Hugbert giving a hug: he drives up to you, asks, squeezes harder while the heart on his chest is pressed, and lets go the moment it isn't. The rule that stopped him is written at the top." width="100%">

```sh
bearhug draw hugbert.bear             # every test, right in your terminal
bearhug draw hugbert.bear -o hug.svg  # the same as a picture
bearhug draw run.rec                  # a run you recorded with --record
```

When something goes wrong on the robot, `--record` keeps everything the program
saw. Look at the chart, then play that run again at your desk with `bearhug replay`.

## Use it with the code you have

You don't have to rewrite your robot. Put the motors in Bearhug and keep the
rest. A planner or an AI model can decide what to do, and what reaches the motors
still goes through your rules.

Every one of these works on a file in [examples](examples).

| You have | Run | You get |
|---|---|---|
| Python | `bearhug lib gripper.bear gripper_hw.c --python` | a module to import |
| C or C++ | `bearhug lib gripper.bear` | a library and a header |
| ROS 2 | `bearhug ros2 base.bear` | a package, with sensors and motors as topics |
| A simulator | `bearhug sim lift.bear` | the same program, driven from Python |
| A microcontroller | `bearhug mcu gripper.bear` | C that needs no operating system |
| An editor | `bearhug lsp` | mistakes while you type, and one click that fixes them ([setup](editors)) |
| An AI agent | `bearhug mcp` | check, test and guide as tools ([setup](agents)) |

## How fast it is

About as fast as C. It has no garbage collector, and units cost nothing while the
program runs.

| | C | Rust | Bearhug |
|---|--:|--:|--:|
| fannkuch | 187 ms | 176 ms | 176 ms |
| matrix | 197 ms | 224 ms | 223 ms |
| nbody | 236 ms | 191 ms | 240 ms |
| particles | 93 ms | 400 ms | 100 ms |
| sieve | 202 ms | 206 ms | 222 ms |
| spectral | 306 ms | 306 ms | 310 ms |
| trees | 190 ms | 242 ms | 40 ms |
| words | 561 ms | 525 ms | 621 ms |

<sub>Lower is better. Best of 5 on one cloud machine: 2 cores of a 2.1 GHz Intel
Xeon, Ubuntu 24.04, GCC 13.3, Rust 1.100. `particles` and `trees` use words that
Bearhug has for that kind of work, `columns` and `arena`. C written by hand to do
the same takes 83 ms and 21 ms. Run it yourself with `python3 bench/run.py`.</sub>

## Where it is today

Version 0.3.0. It's young, so here's exactly what has been tried.
[CHANGELOG.md](CHANGELOG.md) says what is new.

- [x] The compiler, the tests and the examples, on Linux (x86 and ARM), macOS and Windows
- [x] Code for a microcontroller, on a Cortex-M3 that a computer pretends to be
- [x] Libraries for C, C++ and Python
- [x] Servo drivers, against a stand-in that speaks their language
- [x] Programs to download, installed on clean Linux, macOS and Windows machines
- [ ] A real robot moved by Bearhug
- [ ] ROS 2 and simulators, tried by us
- [ ] A real microcontroller

The compiler Bearhug started from did run in ROS 2, in simulators and on a real
arm. [NOTICE.md](NOTICE.md) says who did what.

**Keep a real stop button within reach.** Bearhug holds the rules you write. It
can't know about a rule you forgot, a sensor that lies or a loose cable.

## The token

A Bearhug token is planned on Robinhood Chain. **It isn't live yet.** Its address
will be here and on [X](https://x.com/bearhuglang) first, so a Bearhug token that
you see before that isn't ours.

**What it pays for.** The trading fees we earn go back into the project:

- **Development:** the compiler, new features, the guide and the downloads. All of
  it stays free and open source.
- **Grants:** for people who build something with Bearhug.
- **Our own robot:** parts, tools and the time to build Hugbert.

**What you'll use it for**

| | | |
|---|---|---|
| **Hugged records** | first | A hug saved on the chain, so that anybody can look up that this exact code passed. The half that needs no chain works today: `--save` and `verify` |
| **Requests** | planned | Put tokens behind something you want, like support for a certain arm. Whoever builds it gets paid |
| **Votes** | planned | Help pick what gets built next |

**Good to know before you think about it**

- Bearhug is free and open source, and nothing in it needs the token.
- Holding it gives you no share of the fees, the project or Hugbert. Its price can
  go to zero.
- The supply, our own share, how the fees are split and the wallet that collects
  them will be here before it launches.
- Bearhug started from another open source project. [NOTICE.md](NOTICE.md) says
  which one, and who wrote what.
- Robinhood isn't part of Bearhug. Anyone can build on its chain.

## Meet Hugbert

<img src="assets/firsthug.gif" alt="A small bear on wheels drives up to you and asks for a hug. While the heart on his chest is pressed he closes his eyes and hugs, with 6 newtons. Then he lets go." width="100%">

Hugbert is going to be our first real robot. He's a small bear on wheels who takes
every rule seriously, and he'd like a hug.

[His program](examples/hugbert.bear) is written. He drives up to you, stops, and
asks. Press the heart on his chest and he hugs. As soon as nothing presses it, he
lets go, and he also lets go when it gets too tight or when he can't feel you.
Those are rules, so they hold whatever the rest of his program does.

He has no body yet. Until he does, he hugs in a simulation, and you can run it:

```sh
bearhug run examples/hugbert.bear examples/hugbert.c
```

The goal is to put him on a real floor, and to show all of it: the parts, the
code, and what went wrong.

## Questions

<details>
<summary><b>Do I need to know robotics?</b></summary>

No. If you've written some Python or JavaScript, most of this will look familiar.
Start with `bearhug new rover`.
</details>

<details>
<summary><b>Which robots does it work with?</b></summary>

If you can move it from C, you can move it from Bearhug. Each motor and each
sensor is one small C function, and `bearhug hw file.bear` writes that C file for
you to fill in.
</details>

<details>
<summary><b>Does "Hugged" mean my robot is safe?</b></summary>

No. It means the program has no mistakes the compiler can find, and that its tests
pass. It says nothing about the robot, the C code or a rule that's missing.
</details>

<details>
<summary><b>Can an AI write it?</b></summary>

Yes. The whole language is on [one page](docs/guide.md) that a model can read, and
`bearhug mcp` lets it check and test its own work before anything moves.
</details>

## Help out

Try it, break it, and [tell us what happened](https://github.com/bearhuglang/Bearhug/issues).
If you have a robot and a stop button, we'd love to hear how it went.
[CONTRIBUTING.md](CONTRIBUTING.md) says where everything is.

## License

[MIT License](LICENSE)
