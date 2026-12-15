# Review: one problem, three representations

Use this review after the chapter notes. Each answer names the assumption that makes the technique work.

## When is it safe to merge two search states?

When they agree on everything needed to determine future legal actions, costs, and goal status. In a workshop robot example, position alone is insufficient if remaining battery changes which moves are legal. Include charge in the state before hashing.

## When is the shortest route not the cheapest?

Whenever edges differ in cost. A two-hop route of costs 6 and 6 loses to a three-hop route of costs 1, 1 and 1. Breadth-first order minimizes hops, while uniform-cost search minimizes total cost with suitable nonnegative edges and termination assumptions.

## How do admissibility and consistency differ?

Admissibility means the estimate never exceeds true remaining optimal cost. Consistency compares neighboring estimates: the current estimate may not exceed step cost plus the next estimate. With admissible but inconsistent estimates in A* graph search, allow improved paths to reopen closed states rather than treating the first expansion as final.

## What does an AND branch add to a shortest-path model?

It requires several subproblems together. If a workshop job needs both a charged battery and a calibrated arm, finding one alone does not solve it. Alternatives for getting the battery are OR choices. If both branches can share the same setup action, adding their independently computed costs can count that setup twice.

## Is alpha-beta the same as changing the evaluation function?

No. With the same finite search tree and leaf values, correct alpha-beta pruning preserves the minimax value by skipping branches that cannot change it. Changing the heuristic leaf values instead changes the game approximation itself. Move ordering can improve work without changing the value, although tied choices can differ.

## Why negate a conjecture before resolution?

To turn entailment into inconsistency: premises entail the conjecture exactly when the premises plus its negation have no model. The empty clause is a finite certificate of that inconsistency. Failure to derive it in a bounded search is not a certificate of satisfiability.

## Why not replace all existential variables with constants?

A witness may depend on a preceding universal choice. For “every station has some spare,” a Skolem function of the station retains that dependency; using one constant forces the same spare for every station. Skolemization preserves satisfiability in the expanded signature, not equivalence under the original signature.

## What separates a proof of existence from a returned answer?

A refutation can establish existence but discard the term that witnesses it. Answer extraction preserves substitutions or carries answer literals to recover candidate terms. Separately check whether the returned witness is unconditional or tied to assumptions in the proof.

## Where are ordering and pruning not interchangeable?

A priority leaves every allowed choice available in principle, though an unfair scheduler can starve some. A pruning rule removes choices outright and requires an argument that an adequate proof remains. Compare these through a finite budget and through an unbounded completeness claim; they answer different questions.
