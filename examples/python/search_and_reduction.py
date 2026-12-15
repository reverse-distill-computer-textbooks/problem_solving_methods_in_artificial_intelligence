"""Finite graph search and tree-priced problem reduction."""
from heapq import heappop, heappush
from itertools import product
import sys


def graph(sa, sb, ba, ag):
    return [[(1, sa), (2, sb)], [(3, ag)], [(1, ba)], []]


def astar(edges, h, reopen=True):
    best = {0: 0}
    closed = set()
    queue = [(h[0], 0, 0)]
    reopened = 0
    while queue:
        _, cost, node = heappop(queue)
        if best[node] != cost or node in closed:
            continue
        if node == 3:
            return cost, reopened
        closed.add(node)
        for dest, weight in edges[node]:
            trial = cost + weight
            if trial >= best.get(dest, float("inf")):
                continue
            if dest in closed:
                if not reopen:
                    continue
                closed.remove(dest)
                reopened += 1
            best[dest] = trial
            heappush(queue, (trial + h[dest], trial, dest))
    raise ValueError("goal unreachable")


def dijkstra(edges):
    # Deliberately use a frontier scan, not the A* queue or relaxation code.
    settled = set()
    dist = [0] + [float("inf")] * (len(edges) - 1)
    while len(settled) < len(edges):
        node = min((n for n in range(len(edges)) if n not in settled),
                   key=lambda n: (dist[n], n))
        if node == 3:
            return dist[node]
        settled.add(node)
        for dest, w in edges[node]:
            dist[dest] = min(dist[dest], dist[node] + w)
    raise AssertionError("goal missing")


def reductions(a, b, join, direct, alternate):
    # Each node offers OR alternatives (fee, AND list). Children precede parents.
    return [[(a, [])], [(b, [])], [(join, [0, 1]), (direct, [])],
            [(0, [2, 0]), (alternate, [1])]]


def tree_dp(rules):
    values = []
    for alternatives in rules:
        values.append(min(fee + sum(values[c] for c in children)
                          for fee, children in alternatives))
    return values[-1]


def enumerate_costs(rules, node):
    for fee, children in rules[node]:
        for combination in product(*(enumerate_costs(rules, c) for c in children)):
            yield fee + sum(combination)


def demo():
    edges = graph(3, 1, 1, 3)
    h = [0, 0, 4, 0]
    cost, reopened = astar(edges, h)
    print(f"A*: reopened cost={cost}, reopens={reopened}, "
          f"closed-only cost={astar(edges, h, False)[0]}")
    rules = reductions(2, 3, 1, 7, 8)
    print(f"AND/OR: optimal tree cost={tree_dp(rules)}, "
          f"tree costs={','.join(map(str, sorted(enumerate_costs(rules, 3))))}")


def test():
    assert astar(graph(3, 1, 1, 3), [0, 0, 4, 0]) == (5, 1)
    assert astar(graph(3, 1, 1, 3), [0, 0, 4, 0], False) == (6, 0)
    sc = 0
    for sa, sb, ba, ag in product(range(1, 5), repeat=4):
        edges = graph(sa, sb, ba, ag)
        reference = dijkstra(edges)
        for ha, hb in product(range(ag + 1), range(ba + ag + 1)):
            assert astar(edges, [0, ha, hb, 0])[0] == reference
            sc += 1
    rc = 0
    for params in product(range(4), repeat=5):
        rules = reductions(*params)
        assert tree_dp(rules) == min(enumerate_costs(rules, 3))
        rc += 1
    print(f"{sc} admissible A* cases; {rc} reduction cases")


if __name__ == "__main__":
    test() if "--test" in sys.argv[1:] else demo()
