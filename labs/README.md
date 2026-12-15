# Search and reduction labs

These are two experiments in one program, with the same behavior in Python and Rust. Run from the repository root.

```sh
python3 examples/python/search_and_reduction.py
python3 examples/python/search_and_reduction.py --test
rustc --edition=2021 -D warnings examples/rust/search_and_reduction.rs -o /tmp/nil-search
/tmp/nil-search
rustc --edition=2021 -D warnings --test examples/rust/search_and_reduction.rs -o /tmp/nil-search-tests
/tmp/nil-search-tests
/tmp/nil-search --test
```

```text
A*: reopened cost=5, reopens=1, closed-only cost=6
AND/OR: optimal tree cost=8, tree costs=8,9,11
```

**Reopening.** The start has edges to A and B costing 3 and 1. B reaches A for 1; A reaches the goal for 3. Set the heuristic to 4 at B and 0 elsewhere. It never overestimates but violates consistency at B→A. The heap expands A before B, so dropping B’s later improvement loses the cheapest route. The finite check compares 5,696 weight/heuristic combinations against an independent Dijkstra frontier scan.

**Reduction.** Each rule choice requires all of its listed children; an empty list is a primitive with the rule’s fee. The input is a small acyclic family in topological order. The check compares bottom-up minimum costs with explicit combinations of proof trees for 1,024 fee tuples. Repeated subgoals incur repeated charges; shared execution costs need a different objective.
