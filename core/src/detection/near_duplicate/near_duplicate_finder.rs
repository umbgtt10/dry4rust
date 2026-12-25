// Copyright (c) 2026 Matjaz Domen Pecan
// Copyright 2026 Umberto Gotti <umberto.gotti@umbertogotti.dev>
// Licensed under the MIT License
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::iter::successors;

use crate::detection::groups::duplicate_group::DuplicateGroup;
use crate::detection::near_duplicate::pair_key::PairKey;
use crate::detection::near_duplicate::pair_scanner::PairScanner;
use crate::detection::near_duplicate::similarity_pair::SimilarityPair;
use crate::detection::near_duplicate::union_find::UnionFind;
use crate::parsing::node::fingerprint::Fingerprint;
use crate::parsing::units::code_unit::CodeUnit;

/// Finds groups of units that are similar without being identical.
///
/// The work is four steps, and each is a method here: drop units already
/// accounted for as exact duplicates, bucket what remains so that only
/// plausibly-similar units are ever compared, score the pairs inside each
/// bucket, and close those pairs transitively into groups.
pub struct NearDuplicateFinder {
    threshold: f64,
}

type Scores = BTreeMap<PairKey, f64>;

impl NearDuplicateFinder {
    #[must_use]
    pub const fn new(threshold: f64) -> Self {
        Self { threshold }
    }

    /// Group `units` by similarity, ignoring any whose fingerprint appears in
    /// `exact_fingerprints`.
    #[must_use]
    pub fn find(
        &self,
        units: &[CodeUnit],
        exact_fingerprints: &[Fingerprint],
    ) -> Vec<DuplicateGroup> {
        let candidates = Self::candidates(units, exact_fingerprints);
        if candidates.len() < 2 {
            return Vec::new();
        }
        let pairs = PairScanner::new(self.threshold).scan(&candidates);
        let groups = self.build_groups(&candidates, &pairs);
        Self::ranked(groups)
    }

    fn build_groups(
        &self,
        candidates: &[&CodeUnit],
        pairs: &[SimilarityPair],
    ) -> Vec<DuplicateGroup> {
        let mut forest = UnionFind::new(candidates.len());
        let mut scores: Scores = BTreeMap::new();
        for pair in pairs {
            forest.union(pair.left(), pair.right());
            scores.insert(pair.key(), pair.score());
        }
        forest
            .groups()
            .into_iter()
            .filter(|members| members.len() > 1)
            .map(|members| self.group_from(candidates, &members, &scores))
            .collect()
    }

    /// Units not already reported as exact duplicates.
    fn candidates<'a>(
        units: &'a [CodeUnit],
        exact_fingerprints: &[Fingerprint],
    ) -> Vec<&'a CodeUnit> {
        let exact: BTreeSet<Fingerprint> = exact_fingerprints.iter().copied().collect();
        units
            .iter()
            .filter(|unit| !exact.contains(&unit.fingerprint))
            .collect()
    }

    /// A group is only as similar as its least similar pair, so that is the
    /// score it reports.
    fn group_from(
        &self,
        candidates: &[&CodeUnit],
        member_indices: &[usize],
        scores: &Scores,
    ) -> DuplicateGroup {
        let members: Vec<CodeUnit> = member_indices
            .iter()
            .map(|&i| candidates[i].clone())
            .collect();
        let member_fingerprints: Vec<Fingerprint> =
            members.iter().map(|unit| unit.fingerprint).collect();
        DuplicateGroup::new(
            Fingerprint::from_fingerprints(&member_fingerprints),
            members,
            self.weakest_link(member_indices, scores),
        )
    }

    /// Biggest groups first, then most similar, then by fingerprint so that
    /// ties resolve the same way on every run.
    fn ranked(mut groups: Vec<DuplicateGroup>) -> Vec<DuplicateGroup> {
        groups.sort_by(|a, b| {
            b.members()
                .len()
                .cmp(&a.members().len())
                .then_with(|| {
                    b.similarity()
                        .partial_cmp(&a.similarity())
                        .unwrap_or(Ordering::Equal)
                })
                .then_with(|| a.fingerprint().cmp(&b.fingerprint()))
        });
        groups
    }

    /// The lowest recorded score between any two members.
    ///
    /// Transitive closure means a group can hold members that were never
    /// compared to each other -- A to B and B to C puts A and C together
    /// without an A-C score. When no pair was recorded at all the threshold
    /// stands in, since every pair that built the group cleared it.
    fn weakest_link(&self, member_indices: &[usize], scores: &Scores) -> f64 {
        let lowest = successors(member_indices.split_first(), |(_, rest)| rest.split_first())
            .flat_map(|(&i, rest)| rest.iter().map(move |&j| PairKey::new(i, j)))
            .filter_map(|key| scores.get(&key))
            .copied()
            .fold(f64::INFINITY, f64::min);
        if lowest.is_infinite() {
            self.threshold
        } else {
            lowest
        }
    }
}
