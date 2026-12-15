use std::cmp::Reverse;
use std::collections::BinaryHeap;

type Edges = Vec<Vec<(usize, u32)>>;
type Rules = Vec<Vec<(u32, Vec<usize>)>>;

fn graph(sa: u32, sb: u32, ba: u32, ag: u32) -> Edges {
    vec![vec![(1, sa), (2, sb)], vec![(3, ag)], vec![(1, ba)], vec![]]
}

fn astar(edges: &Edges, h: [u32; 4], reopen: bool) -> (u32, u32) {
    let mut best = [u32::MAX; 4];
    let mut closed = [false; 4];
    let mut queue = BinaryHeap::new();
    best[0] = 0;
    queue.push(Reverse((h[0], 0, 0)));
    let mut reopened = 0;
    while let Some(Reverse((_, cost, node))) = queue.pop() {
        if best[node] != cost || closed[node] {
            continue;
        }
        if node == 3 {
            return (cost, reopened);
        }
        closed[node] = true;
        for &(dest, w) in &edges[node] {
            let trial = cost + w;
            if trial >= best[dest] {
                continue;
            }
            if closed[dest] {
                if !reopen {
                    continue;
                }
                closed[dest] = false;
                reopened += 1;
            }
            best[dest] = trial;
            queue.push(Reverse((trial + h[dest], trial, dest)));
        }
    }
    panic!("goal unreachable")
}

fn dijkstra(edges: &Edges) -> u32 {
    let mut dist = [0, u32::MAX, u32::MAX, u32::MAX];
    let mut settled = [false; 4];
    for _ in 0..4 {
        let n = (0..4).filter(|&i| !settled[i]).min_by_key(|&i| (dist[i], i)).unwrap();
        if n == 3 {
            return dist[n];
        }
        settled[n] = true;
        for &(j, w) in &edges[n] {
            dist[j] = dist[j].min(dist[n] + w);
        }
    }
    unreachable!()
}

fn reductions(a: u32, b: u32, join: u32, direct: u32, alternate: u32) -> Rules {
    vec![vec![(a, vec![])], vec![(b, vec![])],
         vec![(join, vec![0, 1]), (direct, vec![])],
         vec![(0, vec![2, 0]), (alternate, vec![1])]]
}

fn tree_dp(rules: &Rules) -> u32 {
    let mut values = Vec::<u32>::new();
    for alternatives in rules {
        let v = alternatives.iter().map(|(fee, children)| {
            fee + children.iter().map(|&c| values[c]).sum::<u32>()
        }).min().unwrap();
        values.push(v);
    }
    *values.last().unwrap()
}

fn enumerate_costs(rules: &Rules, node: usize) -> Vec<u32> {
    let mut result = Vec::new();
    for (fee, children) in &rules[node] {
        let mut combinations = vec![*fee];
        for &child in children {
            let sub = enumerate_costs(rules, child);
            combinations = combinations.iter().flat_map(|&x| sub.iter().map(move |&y| x + y)).collect();
        }
        result.extend(combinations);
    }
    result
}

#[test]
fn oracles() {
    self_check();
}

fn self_check() {
    let h = [0, 0, 4, 0];
    assert_eq!(astar(&graph(3, 1, 1, 3), h, true), (5, 1));
    assert_eq!(astar(&graph(3, 1, 1, 3), h, false), (6, 0));
    let mut sc = 0;
    for sa in 1..=4 {
        for sb in 1..=4 {
            for ba in 1..=4 {
                for ag in 1..=4 {
                    let edges = graph(sa, sb, ba, ag);
                    let reference = dijkstra(&edges);
                    for ha in 0..=ag {
                        for hb in 0..=ba + ag {
                            assert_eq!(astar(&edges, [0, ha, hb, 0], true).0, reference);
                            sc += 1;
                        }
                    }
                }
            }
        }
    }
    let mut rc = 0;
    for a in 0..4 {
        for b in 0..4 {
            for j in 0..4 {
                for d in 0..4 {
                    for e in 0..4 {
                        let rules = reductions(a, b, j, d, e);
                        assert_eq!(tree_dp(&rules), enumerate_costs(&rules, 3).into_iter().min().unwrap());
                        rc += 1;
                    }
                }
            }
        }
    }
    println!("{sc} admissible A* cases; {rc} reduction cases");
}

fn main() {
    if std::env::args().skip(1).any(|a| a == "--test") {
        self_check();
        return;
    }
    let edges = graph(3, 1, 1, 3);
    let h = [0, 0, 4, 0];
    let (cost, reopened) = astar(&edges, h, true);
    println!("A*: reopened cost={cost}, reopens={reopened}, closed-only cost={}",
             astar(&edges, h, false).0);
    let rules = reductions(2, 3, 1, 7, 8);
    let mut costs = enumerate_costs(&rules, 3);
    costs.sort_unstable();
    let list = costs.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    println!("AND/OR: optimal tree cost={}, tree costs={list}", tree_dp(&rules));
}
