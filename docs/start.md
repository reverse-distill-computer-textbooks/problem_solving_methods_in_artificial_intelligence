# Start here

Nilsson’s 1971 book teaches three different shapes of answer: a sequence of states, a tree of subproblems, or a proof with a witness. Identify the answer shape first. A shortest-path algorithm cannot choose the best tree of obligations unless its state describes all outstanding obligations.

![Three different search results: route, obligation tree, and proof.](../diagrams/solution-shapes.svg)

## Read by problem shape

- [Chapters 1–3](01.md): choose a state, define legal transitions, and compare frontier policies.
- [Chapters 4–5](04.md): distinguish alternatives from joint requirements; decide what counts toward the solution cost.
- [Chapters 6–8](06.md): represent consequences as clauses, extract a witness, and control proof search.
- [Cross-chapter questions](review.md): use these to check whether a model’s assumptions and search guarantees still fit.

## A-star reopening lab

The late-arriving cheaper path improves an already expanded state. The example's admissible heuristic still violates consistency on one edge. A permanent closed set returns cost 6; reopening returns cost 5.

- [Python model](../examples/python/search_and_reduction.py)
- [Rust model](../examples/rust/search_and_reduction.rs)

## AND-OR tree cost lab

The second half compares a bottom-up cost recurrence with explicit enumeration. It charges prerequisites once per occurrence in a proof tree, not once per distinct node.

The [lab instructions](../labs/README.md) show each language’s commands and expected output. Use the solver tests as finite checks, not as a graph-search proof.
