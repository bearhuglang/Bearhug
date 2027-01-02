---
name: bearhug
description: Write, change and check Bearhug (.bear) programs for robots. Use it before you touch a .bear file, and when the person asks about Bearhug, its motor rules or a `bearhug` command.
---

# Bearhug

The `.bear` files here are Bearhug, a programming language for robots
(https://github.com/bearhuglang/Bearhug). It is new, and no model was trained on it. It looks a
little like Rust and is not: there is no `let mut`, no `&`, no `as`, no `null`
and no `loop`. So don't write it from memory.

## Before you write any

Run `bearhug guide` and read it. It is the whole language on one page, for the
compiler that is installed, and its first lines say which parts a first program
needs. The page is long: if your tool cuts long output, write it to a file with
`bearhug guide > guide.txt` and read that. Without the compiler the same page is
at https://raw.githubusercontent.com/bearhuglang/Bearhug/main/docs/guide.md.

## After every change

1. `bearhug check file.bear --json` gives each mistake as one line, with its code,
   its place and a `fix`. Go on until it prints nothing and ends with 0: that
   is a file with no mistake.
   `bearhug fix file.bear` makes the changes that are sure, and prints each one.
2. `bearhug test file.bear` runs the tests of the file, with no robot and no C file.
   At the end it lists the rules of a motor that no test made stop it. Write a
   test for each.
   When one fails, `bearhug draw file.bear` shows what every sensor and motor did
   over time. `bearhug draw run.rec` does that for a recorded run of the robot.
3. `bearhug fmt file.bear` lays the file out the usual way.

After a change to a `motor fn` or a `sensor fn`, also:

4. `bearhug safety file.bear`, and read its "worth a look" list.
5. `bearhug test file.bear --faults` runs the tests again with one sensor quiet,
   frozen or jumping. A marked run is a question, not a mistake: should the
   program have noticed?

`bearhug mcp` has the same as tools, if you can start an MCP server.

## How to write it

- Every limit and every "never" of the task goes into the `motor fn` and
  `sensor fn` declarations: a range type for the value, one `when` line for
  each rule, an `off` value, and `fresh` for how old a reading may be. Not into
  an `if` in the code. The compiler and the running program keep what is
  declared there, and nothing else.
- A call to a motor answers `true` when the value went out and `false` when a
  rule refused it. The answer can't be dropped: `if !set_pump(60) { return }`.
- A sensor that can be quiet gives `T?`, and the program says what happens
  then.
- A number has its unit: `5cm`, `0.2rad/s`, `300ms`.

## What moves a robot

`check`, `test`, `safety`, `fmt` and `replay` move nothing. A program does,
when it is started with the C file that drives the hardware: with `bearhug run`,
after `bearhug build`, or as the node that `bearhug ros2` wrote. Ask the person
before you start one while a robot may be connected.

## What to tell the person

A program that builds keeps the rules that are written in it. That says
nothing about a rule that is missing, and a test without a robot is not a run
on the robot. Say which of these you did.
