# Show me how you do that trick

An agent has been working for ten minutes. Then it writes:

> Done. All tests pass.

Did it run them? The sentence can't tell you. It costs the same to write either
way, and the skill's all-caps warning to VERIFY FIRST costs nothing to ignore.

This chapter is about one old idea that changes the price. Permission stops
being a sentence and becomes a thing: a token that sits in a particular place,
that only certain steps can put there, and that you cannot spend unless you
have it.

## Play before you read

Here is a small net. It guards `git commit`. The dot is a token.

1. Click `commit`.
2. Click `run_tests`, then `commit`. Click `commit` again.
3. Click `edit`, then try `commit` once more.

{{#include ../diagrams/commit-gate.html}}

The first `commit` was refused, and so was the last. No line in this net says
"do not commit untested code". There is no `if`. `commit` needs a token in
`tests_green`; `run_tests` puts one there and `edit` takes it away. The policy
is simply where the token can be.

## The one rule

You have now used all the parts of a **Petri net**:

| Part | Drawn as | Read it as |
|---|---|---|
| Place | circle | Something that can be true: "the tests are green" |
| Token | dot | It is true now |
| Transition | box | Something that can happen: "run the tests" |
| Arc | arrow | What a step needs, and what it leaves behind |

And one rule runs all of it:

> A transition is **enabled** when every place with an arrow into it holds a
> token. When it **fires**, it takes one token from each of those places and
> puts one in each place it points to.

There is one more condition: the places it fills must have room, if they have a
limit.

Look at `commit` again. It has an arrow in from `tests_green` and an arrow back,
so it returns the token it took. That is why you could commit twice after one
test run: nothing had changed in between. `edit` has no arrow back, so it uses
the evidence up.

The arrangement of all tokens at one moment is called a **marking**. It is the
entire state of the process. There is nothing else to remember, with one
exception that the [next chapter](futures.md) owns up to.

## Why not a flowchart?

A flowchart has one "you are here" marker. Real work often doesn't. After a
build, you need tests *and* an approval, and neither has to wait for the other.

Fire `build` and watch one token become two:

{{#include ../diagrams/deploy.html}}

`test` and `approve` can now fire in either order. `deploy` waits for both, and
nobody had to write a scheduler, a flag, or a lock to make it wait.

By his own account, Carl Adam Petri
[began drawing these at 13](https://www2.informatik.uni-hamburg.de/tgi/mitarbeiter/profs/petri/obituary.html),
to picture chemical processes. The fit is easy to see: a reaction consumes what
goes in, produces what comes out, and doesn't care what happens in the next
flask. The theory grew out of his
[1962 dissertation](https://edoc.sub.uni-hamburg.de/informatik/volltexte/2011/160)
on communication with automata.

## Four shapes to recognize

Most nets are built from a few shapes. Learn to spot them and you can read a net
at a glance.

| Shape | What it looks like | What it means | Try it in |
|---|---|---|---|
| Sequence | place → step → place | First this, then that | `run_tests`, above |
| Fork | one step, two arrows out | Both are now required, in any order | `build` |
| Join | one step, two arrows in | Wait for both | `deploy` |
| Choice | one place, two steps drawing from it | One **or** the other; the token can't go to both | `edit` or `commit` |

Fork and choice look alike and mean opposite things. A fork starts at a *box*
and gives you both branches. A choice starts at a *circle* and makes you pick.
Mixing them up is the classic beginner's bug, and you will meet it in person in
[Build one yourself](build.md).

So far you have tried moves one at a time. Next: what if you could try
[all of them](futures.md)?
