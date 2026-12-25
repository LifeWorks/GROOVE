//! Check the aggregate conversion labels when an origin admits two
//! routes. Choosing the second route removes one visit from each edge
//! unique to the first, and adds one on each edge unique to the second.
//! For a full turn on a cycle there are only added edges.
use super::Observations;
use std::cmp::Ordering;
use std::collections::{BTreeMap, VecDeque};

/// The first route is a shortest route. A point may contribute to the
/// alternative only if it has had enough steps to traverse that route.
pub(super) fn plane_counts_possible(
    visits: &[u128],
    observed: &Observations,
    channels: &[(usize, Option<&str>)],
    removed: &[usize],
    added: &[usize],
    limit: u128,
) -> bool {
    let mut lo = 0;
    let mut hi = limit;
    let mut totals = visits.to_vec();
    while lo <= hi {
        let n = lo + (hi - lo) / 2;
        for &e in removed {
            totals[e] = visits[e] - n;
        }
        for &e in added {
            totals[e] = visits[e] + n;
        }
        // A failed assignment identifies a group of labels with
        // insufficient incident visits. Only the side on which this
        // deficit can shrink may still have a solution.
        match assign(&totals, observed, channels, removed, added) {
            Assignment::Complete => return true,
            Assignment::More => lo = n + 1,
            Assignment::Fewer if n > 0 => hi = n - 1,
            _ => return false,
        }
    }
    false
}

enum Assignment {
    More,
    Fewer,
    Complete,
    Impossible,
}

fn assign(
    visits: &[u128],
    observed: &Observations,
    channels: &[(usize, Option<&str>)],
    removed: &[usize],
    added: &[usize],
) -> Assignment {
    let source = 0;
    let silent = observed.len() + 1;
    let states = silent + 1;
    let sink = states + visits.len();
    let mut capacity = vec![BTreeMap::new(); sink + 1];
    let mut labels = BTreeMap::new();
    let mut remaining = visits.iter().sum::<u128>();
    for (i, (name, &count)) in observed.iter().enumerate() {
        let Ok(count) = u128::try_from(count) else {
            return Assignment::Impossible;
        };
        let Some(rest) = remaining.checked_sub(count) else {
            // Changing routes cannot reduce the total number of visits.
            return Assignment::More;
        };
        remaining = rest;
        labels.insert(name.as_str(), i + 1);
        capacity[source].insert(i + 1, count);
    }
    capacity[source].insert(silent, remaining);
    for (i, &count) in visits.iter().enumerate() {
        capacity[states + i].insert(sink, count);
    }
    for &(target, label) in channels {
        let node = match label {
            None => silent,
            Some(name) => match labels.get(name) {
                Some(&node) => node,
                None => return Assignment::Impossible,
            },
        };
        // Only the label demand and the edge count limit an assignment.
        // Every edge offered by a reachable label stays reachable.
        capacity[node].insert(states + target, u128::MAX);
    }

    // A later label may need a state used by an earlier shared label.
    // Follow residual edges to reassign that flow to another target.
    while capacity[source].values().any(|&n| n > 0) {
        let mut parent = vec![None; sink + 1];
        parent[source] = Some(source);
        let mut queue = VecDeque::from([source]);
        while let Some(i) = queue.pop_front() {
            for (&j, &count) in &capacity[i] {
                if count > 0 && parent[j].is_none() {
                    parent[j] = Some(i);
                    queue.push_back(j);
                }
            }
            if parent[sink].is_some() {
                break;
            }
        }
        if parent[sink].is_none() {
            // On the source side of this cut, the label demands exceed
            // the reachable visits. All demands are fixed except silence,
            // which changes by the change in the total number of visits.
            // If silence is reached, count the opposite side in reverse.
            let slope = |edges: &[usize]| -> isize {
                let mut delta = 0;
                for &edge in edges {
                    delta += isize::from(parent[states + edge].is_some())
                        - isize::from(parent[silent].is_some());
                }
                delta
            };
            return match slope(added).cmp(&slope(removed)) {
                Ordering::Greater => Assignment::More,
                Ordering::Less => Assignment::Fewer,
                Ordering::Equal => Assignment::Impossible,
            };
        }
        let mut amount = u128::MAX;
        let mut j = sink;
        while j != source {
            let i = parent[j].unwrap();
            amount = amount.min(capacity[i][&j]);
            j = i;
        }
        j = sink;
        while j != source {
            let i = parent[j].unwrap();
            *capacity[i].get_mut(&j).unwrap() -= amount;
            *capacity[j].entry(i).or_default() += amount;
            j = i;
        }
    }
    Assignment::Complete
}

#[cfg(test)]
mod plane_tests {
    use super::{plane_counts_possible, Observations};
    use std::collections::BTreeSet;

    #[test]
    fn two_routes_match_direct_label_enumeration_for_both_path_lengths() {
        // Two points can each take a direct edge or two steps via an
        // intermediate. In the second graph both routes have two edges.
        // An unrelated point has already contributed one B.
        let labels = [Some("A"), Some("B"), None];
        for p in 1..8 {
            for q in 1..8 {
                for r in 1..8 {
                    let mut channels = vec![(3, None), (4, Some("B"))];
                    for (edge, mask) in [(0, p), (1, q), (2, r)] {
                        for (i, label) in labels.into_iter().enumerate() {
                            if mask & (1 << i) != 0 {
                                channels.push((edge, label));
                            }
                        }
                    }
                    let choices = |edge| {
                        channels
                            .iter()
                            .filter(move |(e, _)| *e == edge)
                            .map(|(_, name)| {
                                (i64::from(*name == Some("A")), i64::from(*name == Some("B")))
                            })
                    };
                    let mut single = BTreeSet::new();
                    single.extend(choices(0));
                    for (a, b) in choices(1) {
                        for (c, d) in choices(2) {
                            single.insert((a + c, b + d));
                        }
                    }
                    let mut possible = BTreeSet::new();
                    for &(a, b) in &single {
                        for &(c, d) in &single {
                            possible.insert((a + c, b + d + 1));
                        }
                    }
                    for a in 0..=6 {
                        for b in 0..=6 - a {
                            let observed = Observations::from([("A".into(), a), ("B".into(), b)]);
                            for (base, short) in [(0, &[0][..]), (2, &[0, 3][..])] {
                                assert_eq!(
                                    plane_counts_possible(
                                        &[2, 0, 0, base, 1],
                                        &observed,
                                        &channels,
                                        short,
                                        &[1, 2],
                                        2
                                    ),
                                    possible.contains(&(a, b)),
                                    "A={a} B={b} p={p} q={q} r={r} base={base}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn cycle_counts_match_every_labeling_through_three_full_turns() {
        // One extra visit to the first edge, and an unrelated visit
        // which competes for the same A counter. Enumerate histories
        // separately from the search over whole-cycle capacities.
        let labels = [Some("A"), Some("B"), None];
        for p in 1..8 {
            for q in 1..8 {
                let mut channels = vec![(2, Some("A"))];
                for (edge, mask) in [(0, p), (1, q)] {
                    for (i, label) in labels.into_iter().enumerate() {
                        if mask & (1 << i) != 0 {
                            channels.push((edge, label));
                        }
                    }
                }
                let mut counts = BTreeSet::from([(1i64, 0i64)]);
                let mut possible = BTreeSet::new();
                for step in 0..7 {
                    let mut next = BTreeSet::new();
                    for &(edge, label) in &channels {
                        if edge == step % 2 {
                            for &(a, b) in &counts {
                                next.insert((
                                    a + i64::from(label == Some("A")),
                                    b + i64::from(label == Some("B")),
                                ));
                            }
                        }
                    }
                    counts = next;
                    if step % 2 == 0 {
                        possible.extend(counts.iter().copied());
                    }
                }
                for a in 0..=9 {
                    for b in 0..=9 {
                        let observed = Observations::from([("A".into(), a), ("B".into(), b)]);
                        assert_eq!(
                            plane_counts_possible(
                                &[1, 0, 1],
                                &observed,
                                &channels,
                                &[],
                                &[0, 1],
                                3
                            ),
                            possible.contains(&(a, b)),
                            "P={p} Q={q} A={a} B={b}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn many_silent_turns_use_aggregate_counts() {
        let observed = Observations::from([("A".into(), 1_000_000_000_000)]);
        let channels = [(0, Some("A")), (1, None)];
        for (max, expected) in [
            (999_999_999_999, false),
            (1_000_000_000_000, true),
            (u128::from(u64::MAX), true),
        ] {
            assert_eq!(
                plane_counts_possible(&[0, 0], &observed, &channels, &[], &[0, 1], max),
                expected
            );
        }
    }

    #[test]
    fn shared_and_silent_labels_match_every_two_target_assignment() {
        // Each state can be reached by any nonempty subset of A, B
        // and the unobserved channel. Enumerate the possibilities for
        // two P points and one Q point independently of the flow solver.
        let labels = [Some("A"), Some("B"), None];
        for p in 1..8 {
            for q in 1..8 {
                let mut allowed = Vec::new();
                let mut counts = BTreeSet::from([(0i64, 0i64)]);
                for (state, mask) in [(1, p), (1, p), (2, q)] {
                    let mut next = BTreeSet::new();
                    for (i, label) in labels.into_iter().enumerate() {
                        if mask & (1 << i) == 0 {
                            continue;
                        }
                        allowed.push((state, label));
                        for &(a, b) in &counts {
                            next.insert((a + i64::from(i == 0), b + i64::from(i == 1)));
                        }
                    }
                    counts = next;
                }
                for a in -1..=4 {
                    for b in -1..=4 {
                        let observed = Observations::from([("A".into(), a), ("B".into(), b)]);
                        assert_eq!(
                            plane_counts_possible(&[0, 2, 1], &observed, &allowed, &[], &[], 0),
                            counts.contains(&(a, b)),
                            "P={p} Q={q} A={a} B={b}"
                        );
                    }
                }
            }
        }
    }
}
