//! Where the lettered lanes stand: a [`Layout`], the stage as a box split left and right or top
//! and bottom, each half a lane or split again.
//!
//! The layout is set apart from which parts are on the lanes: it only knows each lane by its
//! [`Letter`]. This module draws nothing and holds no app state, so all of it is tested on its own:
//! the boxes a stage gives each lane ([`Layout::rects`]), the dividers between them and their
//! drag ([`Layout::dividers`], [`Layout::drag`]), docking and swapping lanes dropped on one
//! another ([`Layout::drop_at`], [`Layout::dock`], [`Layout::swap`]), the shapes offered for a
//! number of lanes ([`Layout::shapes`]), and the layout as text ([`Layout::to_text`],
//! [`Layout::parse`]). See [the
//! decision](../../../docs/decisions/display.md#the-lanes-stand-in-a-layout-of-boxes-split-in-two).
//!
//! A run of splits the same way is a row (or a column) of equal boxes however it nests: `A|B|C`
//! is three equal columns, kept as `(A|B)|C` with the outer split at two thirds, as reading the
//! text left to right builds it.

use sdl3::render::FRect;
use sm_locale::Locale;

use crate::lane::Letter;

/// The ratios a dragged divider snaps to: a quarter, a third, a half, two thirds and three
/// quarters of the box it splits.
pub const SNAPS: [f32; 5] = [0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 0.75];

/// How near a snap a dragged divider must come to stop on it, as a share of the box it splits.
const SNAP_REACH: f32 = 0.03;

/// The least share of a split's box either side keeps when its divider is dragged.
const MIN_SIDE: f32 = 0.1;

/// The share of a box, each way, that is its middle when a lane is dropped on it: a drop there
/// swaps the two lanes, and a drop outside it docks on the nearest edge.
const MIDDLE: f32 = 0.4;

/// Which way a box is split in two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Split {
    /// Side by side, the first on the left; written `|`.
    Across,
    /// One over the other, the first on top; written `/`.
    Down,
}

impl Split {
    /// The character the split is written with: `|` or `/`.
    #[must_use]
    pub fn char(self) -> char {
        match self {
            Split::Across => '|',
            Split::Down => '/',
        }
    }

    /// The other way: [`Across`](Split::Across) for [`Down`](Split::Down) and back.
    #[must_use]
    pub fn turned(self) -> Split {
        match self {
            Split::Across => Split::Down,
            Split::Down => Split::Across,
        }
    }
}

/// A box of the layout: a lane, or a split into two boxes.
#[derive(Clone, PartialEq, Debug)]
enum Node {
    /// The lane with this letter fills the box.
    Lane(Letter),
    /// The box split in two.
    Split {
        /// Which way it is split.
        split: Split,
        /// The first box's share of the room, from 0 to 1.
        ratio: f32,
        /// The left or top box.
        first: Box<Node>,
        /// The right or bottom box.
        second: Box<Node>,
    },
}

/// The lanes' layout: the stage as a tree of boxes split in two, each leaf a lettered lane.
///
/// Empty by default, with no lane. A letter is in it at most once.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Layout {
    /// The whole stage's box, `None` while there is no lane.
    root: Option<Node>,
}

/// An edge of a lane's box, where another lane dropped on it docks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Edge {
    /// The left edge: the lane dropped goes to the left of the box.
    Left,
    /// The right edge: the lane dropped goes to the right of the box.
    Right,
    /// The top edge: the lane dropped goes above the box.
    Top,
    /// The bottom edge: the lane dropped goes below the box.
    Bottom,
}

/// Where on a lane's box another lane is dropped: on an edge, to dock beside it, or on its
/// middle, to swap the two.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Drop {
    /// Near this edge: the lane dropped docks there ([`Layout::dock`]).
    Edge(Edge),
    /// In the middle: the two lanes swap places ([`Layout::swap`]).
    Middle,
}

/// A divider between the two halves of a split, both of which show a lane: what a drag moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Divider {
    /// Which split it is, the same for as long as the tree keeps its shape: what
    /// [`Layout::drag`] is given.
    pub id: usize,
    /// Which way the split goes: an [`Across`](Split::Across) divider is upright and drags left
    /// and right, a [`Down`](Split::Down) one lies flat and drags up and down.
    pub split: Split,
    /// The room between the two halves, the gap the lanes are drawn apart by: where the divider
    /// is grabbed. As thin as that gap, so a screen may grab a little around it.
    pub gap: FRect,
    /// The split's whole box, both halves and the gap: what a drag measures the pointer across.
    pub span: FRect,
}

/// Why a layout's text could not be read; positions count characters from 1.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayoutError {
    /// There is no text, or only spaces.
    Empty,
    /// Something stands where a lane was expected that is not one of the letters A to F.
    UnknownLetter {
        /// What was found.
        found: char,
        /// Where, from 0.
        at: usize,
    },
    /// A letter is written twice: a lane stands in one box only.
    LetterTwice(Letter),
    /// A bracket is opened and never closed, or closed and never opened.
    Unbalanced {
        /// Where the bracket is, from 0.
        at: usize,
    },
    /// A ratio is not a whole number of percent from 1 to 99.
    BadRatio {
        /// Where its `:` is, from 0.
        at: usize,
    },
    /// A ratio comes after the last box of a run, with no split for it to set.
    RatioWithoutSplit {
        /// Where its `:` is, from 0.
        at: usize,
    },
    /// The text ends, or an operator or bracket comes, where a lane was expected.
    MissingLane {
        /// Where, from 0; the text's length when it ended.
        at: usize,
    },
    /// Something follows a lane that is not `|`, `/`, `:`, a closing bracket or the end.
    Trailing {
        /// What was found.
        found: char,
        /// Where, from 0.
        at: usize,
    },
}

impl std::fmt::Display for LayoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LayoutError::Empty => write!(f, "the layout is empty: name at least one lane, A to F"),
            LayoutError::UnknownLetter { found, at } => write!(
                f,
                "'{found}' at character {} is not a lane: lanes are A to F",
                at + 1
            ),
            LayoutError::LetterTwice(letter) => {
                write!(
                    f,
                    "lane {letter} is written twice: a lane stands in one box"
                )
            }
            LayoutError::Unbalanced { at } => {
                write!(f, "the bracket at character {} is not matched", at + 1)
            }
            LayoutError::BadRatio { at } => write!(
                f,
                "the ratio at character {} must be a whole percent from 1 to 99",
                at + 1
            ),
            LayoutError::RatioWithoutSplit { at } => write!(
                f,
                "the ratio at character {} has no split after it to set",
                at + 1
            ),
            LayoutError::MissingLane { at } => {
                write!(f, "a lane or '(' is missing at character {}", at + 1)
            }
            LayoutError::Trailing { found, at } => write!(
                f,
                "'{found}' at character {} should be '|', '/', ':', ')' or the end",
                at + 1
            ),
        }
    }
}

impl std::error::Error for LayoutError {}

impl Node {
    /// A split of `first` and `second`, `first` taking `ratio` of the room.
    fn split(split: Split, ratio: f32, first: Node, second: Node) -> Node {
        Node::Split {
            split,
            ratio,
            first: Box::new(first),
            second: Box::new(second),
        }
    }

    /// A split of `first` and `second` that leaves every box of its run of `split` the same
    /// size.
    fn even(split: Split, first: Node, second: Node) -> Node {
        let ratio = even_ratio(split, &first, &second);
        Node::split(split, ratio, first, second)
    }

    /// The letters in the box, in reading order, pushed onto `out`.
    fn letters(&self, out: &mut Vec<Letter>) {
        match self {
            Node::Lane(letter) => out.push(*letter),
            Node::Split { first, second, .. } => {
                first.letters(out);
                second.letters(out);
            }
        }
    }

    /// Whether a lane in the box is shown.
    fn any_shown(&self, shown: &dyn Fn(Letter) -> bool) -> bool {
        match self {
            Node::Lane(letter) => shown(*letter),
            Node::Split { first, second, .. } => first.any_shown(shown) || second.any_shown(shown),
        }
    }

    /// How many boxes the box stands for in a run of splits `split`: its own boxes if it is
    /// split that way too, else 1.
    fn run_len(&self, split: Split) -> usize {
        match self {
            Node::Split {
                split: s,
                first,
                second,
                ..
            } if *s == split => first.run_len(split) + second.run_len(split),
            _ => 1,
        }
    }

    /// Every lane in the box written, in reading order, as the next of `letters`.
    fn relabel(&mut self, letters: &mut impl Iterator<Item = Letter>) {
        match self {
            Node::Lane(l) => {
                if let Some(next) = letters.next() {
                    *l = next;
                }
            }
            Node::Split { first, second, .. } => {
                first.relabel(letters);
                second.relabel(letters);
            }
        }
    }

    /// The lane `letter`'s leaf, if it is in the box.
    fn leaf_mut(&mut self, letter: Letter) -> Option<&mut Node> {
        if matches!(self, Node::Lane(l) if *l == letter) {
            return Some(self);
        }
        match self {
            Node::Lane(_) => None,
            Node::Split { first, second, .. } => {
                first.leaf_mut(letter).or_else(|| second.leaf_mut(letter))
            }
        }
    }

    /// The ratio of the split numbered `id` in preorder, counting from `*next`.
    fn ratio_mut(&mut self, id: usize, next: &mut usize) -> Option<&mut f32> {
        match self {
            Node::Lane(_) => None,
            Node::Split {
                ratio,
                first,
                second,
                ..
            } => {
                let here = *next;
                *next += 1;
                if here == id {
                    return Some(ratio);
                }
                if let Some(found) = first.ratio_mut(id, next) {
                    return Some(found);
                }
                second.ratio_mut(id, next)
            }
        }
    }

    /// The box with the lane `letter` taken out, its sibling taking its parent's place; `None`
    /// when the box was that lane alone.
    fn without(self, letter: Letter) -> Option<Node> {
        match self {
            Node::Lane(l) if l == letter => None,
            Node::Lane(_) => Some(self),
            Node::Split {
                split,
                ratio,
                first,
                second,
            } => match (first.without(letter), second.without(letter)) {
                (Some(first), Some(second)) => Some(Node::split(split, ratio, first, second)),
                (Some(only), None) | (None, Some(only)) => Some(only),
                (None, None) => None,
            },
        }
    }

    /// The box with every split the other way, ratios kept.
    fn turned(&self) -> Node {
        match self {
            Node::Lane(letter) => Node::Lane(*letter),
            Node::Split {
                split,
                ratio,
                first,
                second,
            } => Node::split(split.turned(), *ratio, first.turned(), second.turned()),
        }
    }

    /// Every letter `a` written as `b` and every `b` as `a`.
    fn swap(&mut self, a: Letter, b: Letter) {
        match self {
            Node::Lane(l) if *l == a => *l = b,
            Node::Lane(l) if *l == b => *l = a,
            Node::Lane(_) => {}
            Node::Split { first, second, .. } => {
                first.swap(a, b);
                second.swap(a, b);
            }
        }
    }

    /// The box with each run of same-way splits made one list, ratios dropped: what
    /// [`Layout::same_shape`] compares.
    fn shape(&self) -> Shape {
        match self {
            Node::Lane(letter) => Shape::Lane(*letter),
            Node::Split { split, .. } => {
                let mut boxes = Vec::new();
                self.run_shapes(*split, &mut boxes);
                Shape::Run(*split, boxes)
            }
        }
    }

    /// The shapes of the boxes of the run of splits `split` the box is in, pushed in order.
    fn run_shapes(&self, split: Split, out: &mut Vec<Shape>) {
        match self {
            Node::Split {
                split: s,
                first,
                second,
                ..
            } if *s == split => {
                first.run_shapes(split, out);
                second.run_shapes(split, out);
            }
            _ => out.push(self.shape()),
        }
    }

    /// The box written out, its brackets and ratios as [`Layout::to_text`] says.
    fn write(&self, out: &mut String) {
        match self {
            Node::Lane(letter) => out.push(letter.char()),
            Node::Split {
                split,
                ratio,
                first,
                second,
            } => {
                let first_same = matches!(**first, Node::Split { split: s, .. } if s == *split);
                if first_same || matches!(**first, Node::Lane(_)) {
                    first.write(out);
                } else {
                    out.push('(');
                    first.write(out);
                    out.push(')');
                }
                let percent = to_percent(*ratio);
                if percent != to_percent(even_ratio(*split, first, second)) {
                    out.push(':');
                    out.push_str(&percent.to_string());
                }
                out.push(split.char());
                if let Node::Lane(letter) = **second {
                    out.push(letter.char());
                } else {
                    out.push('(');
                    second.write(out);
                    out.push(')');
                }
            }
        }
    }
}

/// The ratio of a split `split` of `first` and `second` that leaves every box of its run the
/// same size.
fn even_ratio(split: Split, first: &Node, second: &Node) -> f32 {
    let a = first.run_len(split) as f32;
    let b = second.run_len(split) as f32;
    a / (a + b)
}

/// A ratio as a whole percent, 1 to 99.
fn to_percent(ratio: f32) -> u32 {
    ((ratio * 100.0).round() as u32).clamp(1, 99)
}

/// How many boxes each of `boxes` holds, as [`Layout::name`] says them: `2 · 1`. A box that is
/// one lane counts 1, a row (or column) of lanes its length, and one split again its own counts
/// in brackets, `(1 · 2)`.
fn box_counts(boxes: &[Shape]) -> String {
    boxes
        .iter()
        .map(|shape| match shape {
            Shape::Lane(_) => "1".to_owned(),
            Shape::Run(_, inner) if inner.iter().all(|b| matches!(b, Shape::Lane(_))) => {
                inner.len().to_string()
            }
            Shape::Run(_, inner) => format!("({})", box_counts(inner)),
        })
        .collect::<Vec<_>>()
        .join(" · ")
}

/// A box's shape with each run of same-way splits as one list of boxes, ratios dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Shape {
    /// A lane.
    Lane(Letter),
    /// A run of boxes split the same way, in order.
    Run(Split, Vec<Shape>),
}

impl Shape {
    /// The shape as a tree of equal boxes: each run nested from the left, its boxes the same
    /// size.
    fn to_node(&self) -> Node {
        match self {
            Shape::Lane(letter) => Node::Lane(*letter),
            Shape::Run(split, boxes) => {
                let mut boxes = boxes.iter().map(Shape::to_node);
                let first = boxes.next().expect("a run has two boxes or more");
                boxes.fold(first, |acc, next| Node::even(*split, acc, next))
            }
        }
    }
}

/// The two halves of `r` split `split` at `ratio`, `gap` apart, and the gap between them.
fn cut(r: FRect, split: Split, ratio: f32, gap: f32) -> (FRect, FRect, FRect) {
    match split {
        Split::Across => {
            let room = (r.w - gap).max(0.0);
            let gap = r.w - room;
            let w = room * ratio;
            (
                FRect::new(r.x, r.y, w, r.h),
                FRect::new(r.x + w, r.y, gap, r.h),
                FRect::new(r.x + w + gap, r.y, room - w, r.h),
            )
        }
        Split::Down => {
            let room = (r.h - gap).max(0.0);
            let gap = r.h - room;
            let h = room * ratio;
            (
                FRect::new(r.x, r.y, r.w, h),
                FRect::new(r.x, r.y + h, r.w, gap),
                FRect::new(r.x, r.y + h + gap, r.w, room - h),
            )
        }
    }
}

/// What a walk over the tree finds: each shown lane's box and each divider.
struct Walk<'a> {
    /// Whether a lane is shown.
    shown: &'a dyn Fn(Letter) -> bool,
    /// The room between two halves that both show a lane.
    gap: f32,
    /// The next split's number, in preorder.
    next_id: usize,
    /// Each shown lane's box, in reading order.
    rects: Vec<(Letter, FRect)>,
    /// Each split with a shown lane on both sides.
    dividers: Vec<Divider>,
}

impl<'a> Walk<'a> {
    /// The walk of `root` over `area`.
    fn over(root: Option<&Node>, area: FRect, shown: &'a dyn Fn(Letter) -> bool, gap: f32) -> Self {
        let mut walk = Walk {
            shown,
            gap,
            next_id: 0,
            rects: Vec::new(),
            dividers: Vec::new(),
        };
        if let Some(root) = root {
            walk.visit(root, Some(area));
        }
        walk
    }

    /// Visits `node`, standing in `rect`, or taking no room when it is `None`.
    fn visit(&mut self, node: &Node, rect: Option<FRect>) {
        match node {
            Node::Lane(letter) => {
                if let Some(r) = rect
                    && (self.shown)(*letter)
                {
                    self.rects.push((*letter, r));
                }
            }
            Node::Split {
                split,
                ratio,
                first,
                second,
            } => {
                let id = self.next_id;
                self.next_id += 1;
                let (a, b) = match rect {
                    None => (None, None),
                    Some(r) => match (first.any_shown(self.shown), second.any_shown(self.shown)) {
                        (true, true) => {
                            let (a, gap, b) = cut(r, *split, *ratio, self.gap);
                            self.dividers.push(Divider {
                                id,
                                split: *split,
                                gap,
                                span: r,
                            });
                            (Some(a), Some(b))
                        }
                        (true, false) => (Some(r), None),
                        (false, true) => (None, Some(r)),
                        (false, false) => (None, None),
                    },
                };
                self.visit(first, a);
                self.visit(second, b);
            }
        }
    }
}

/// Whether `r` holds the point `(x, y)`, its right and bottom edges left out.
fn holds(r: FRect, (x, y): (f32, f32)) -> bool {
    x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h
}

/// Every way to stand the lanes `letters[lo..hi]` (two or more) in a run of splits `split`, each
/// box a lane or a run the other way.
fn runs(letters: &[Letter], split: Split) -> Vec<Shape> {
    let other = match split {
        Split::Across => Split::Down,
        Split::Down => Split::Across,
    };
    let mut out = Vec::new();
    for sizes in compositions(letters.len()) {
        let mut choices: Vec<Vec<Shape>> = vec![Vec::new()];
        let mut at = 0;
        for size in sizes {
            let part = &letters[at..at + size];
            at += size;
            let options = if size == 1 {
                vec![Shape::Lane(part[0])]
            } else {
                runs(part, other)
            };
            choices = choices
                .into_iter()
                .flat_map(|prefix| {
                    options.iter().map(move |option| {
                        let mut next = prefix.clone();
                        next.push(option.clone());
                        next
                    })
                })
                .collect();
        }
        out.extend(choices.into_iter().map(|boxes| Shape::Run(split, boxes)));
    }
    out
}

/// Every way to cut `n` into two parts or more, in order: the most parts first, then by the
/// parts' sizes from the first.
fn compositions(n: usize) -> Vec<Vec<usize>> {
    fn all(n: usize, out: &mut Vec<Vec<usize>>, prefix: &mut Vec<usize>) {
        if n == 0 {
            out.push(prefix.clone());
            return;
        }
        for first in 1..=n {
            prefix.push(first);
            all(n - first, out, prefix);
            prefix.pop();
        }
    }
    let mut out = Vec::new();
    all(n, &mut out, &mut Vec::new());
    out.retain(|parts| parts.len() >= 2);
    out.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    out
}

/// `letters` as one run of splits `split`, every box a lane.
fn row(letters: &[Letter], split: Split) -> Shape {
    Shape::Run(split, letters.iter().map(|l| Shape::Lane(*l)).collect())
}

/// `letters` in runs of `sizes` lanes split `inner`, the runs themselves split `outer`.
fn grid(letters: &[Letter], sizes: &[usize], outer: Split, inner: Split) -> Shape {
    let mut at = 0;
    let boxes = sizes
        .iter()
        .map(|&size| {
            let part = &letters[at..at + size];
            at += size;
            if size == 1 {
                Shape::Lane(part[0])
            } else {
                row(part, inner)
            }
        })
        .collect();
    Shape::Run(outer, boxes)
}

impl Layout {
    /// The lanes in the layout, in reading order: the first box of each split before the second.
    #[must_use]
    pub fn letters(&self) -> Vec<Letter> {
        let mut out = Vec::new();
        if let Some(root) = &self.root {
            root.letters(&mut out);
        }
        out
    }

    /// Whether the lane `letter` has a box in the layout.
    #[must_use]
    pub fn contains(&self, letter: Letter) -> bool {
        self.letters().contains(&letter)
    }

    /// Whether the layout has no lane.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    /// Adds the lane `letter`, if it is not in the layout yet, halving the largest box.
    ///
    /// The new lane's place is in the reading order the lanes have, at its letter: before the
    /// first lane with a later letter, or last. The boxes are measured with every lane shown on
    /// a stage `size` wide and tall, and the largest is halved along its longer side, across
    /// when it is at least as wide as it is tall and down when it is taller. Of boxes the same
    /// size, the one just before the new lane's place is halved, the new lane taking its second
    /// half; then the one just after, the new lane taking its first half; then the first in
    /// reading order. In an empty layout the lane is the whole stage.
    ///
    /// The lanes then take the boxes in that reading order, so lanes in letter order stay in
    /// letter order, one of the [shapes](Layout::shapes) offered. When the box halved is beside
    /// the new lane's place no lane moves; otherwise the lanes between it and that place each
    /// move one box on.
    pub fn add(&mut self, letter: Letter, size: (f32, f32)) {
        if self.contains(letter) {
            return;
        }
        let Some(root) = &mut self.root else {
            self.root = Some(Node::Lane(letter));
            return;
        };
        let mut order = Vec::new();
        root.letters(&mut order);
        let at = order
            .iter()
            .position(|&l| l > letter)
            .unwrap_or(order.len());
        let before = at.checked_sub(1).map(|i| order[i]);
        let after = order.get(at).copied();
        let area = FRect::new(0.0, 0.0, size.0, size.1);
        let rects = Walk::over(Some(&*root), area, &|_| true, 0.0).rects;
        let largest = rects.iter().map(|(_, r)| r.w * r.h).fold(0.0, f32::max);
        let largest: Vec<(Letter, FRect)> = rects
            .into_iter()
            .filter(|(_, r)| r.w * r.h * (1.0 + 1e-4) + f32::EPSILON >= largest)
            .collect();
        let pick = |want: Option<Letter>| largest.iter().find(|(l, _)| Some(*l) == want);
        let (halved, r, first) = match (pick(before), pick(after)) {
            (Some(&(l, r)), _) => (l, r, false),
            (None, Some(&(l, r))) => (l, r, true),
            (None, None) => {
                let Some(&(l, r)) = largest.first() else {
                    return;
                };
                (l, r, false)
            }
        };
        let split = if r.w >= r.h {
            Split::Across
        } else {
            Split::Down
        };
        order.insert(at, letter);
        if let Some(leaf) = root.leaf_mut(halved) {
            let old = std::mem::replace(leaf, Node::Lane(letter));
            *leaf = if first {
                Node::split(split, 0.5, Node::Lane(letter), old)
            } else {
                Node::split(split, 0.5, old, Node::Lane(letter))
            };
        }
        root.relabel(&mut order.into_iter());
    }

    /// Takes the lane `letter` out; the box it shared a split with takes the split's place, and
    /// every other split keeps its ratio.
    pub fn remove(&mut self, letter: Letter) {
        self.root = self.root.take().and_then(|root| root.without(letter));
    }

    /// Each shown lane's box on a stage `area`, in reading order.
    ///
    /// A box with no shown lane in it takes no room: the split it is in gives the whole of its
    /// box to the other side, so a hidden lane's box closes up and comes back where it was when
    /// shown. The two halves of a split that both show a lane are `gap` apart.
    #[must_use]
    pub fn rects(
        &self,
        area: FRect,
        shown: impl Fn(Letter) -> bool,
        gap: f32,
    ) -> Vec<(Letter, FRect)> {
        Walk::over(self.root.as_ref(), area, &shown, gap).rects
    }

    /// The dividers on a stage `area`, as [`Layout::rects`] lays it out: one for each split that
    /// shows a lane on both sides, in preorder.
    #[must_use]
    pub fn dividers(&self, area: FRect, shown: impl Fn(Letter) -> bool, gap: f32) -> Vec<Divider> {
        Walk::over(self.root.as_ref(), area, &shown, gap).dividers
    }

    /// Moves the divider `id` to the pointer at `at`, on the stage as [`Layout::dividers`] lays
    /// it out.
    ///
    /// The split's ratio becomes where the pointer is across its box, snapped to the nearest of
    /// [`SNAPS`] within 0.03 of it, and kept from leaving either side under 0.1 of the box. A
    /// divider not on the stage, or a box with no room to share, is left as it is.
    pub fn drag(
        &mut self,
        id: usize,
        at: (f32, f32),
        area: FRect,
        shown: impl Fn(Letter) -> bool,
        gap: f32,
    ) {
        let Some(divider) = self
            .dividers(area, shown, gap)
            .into_iter()
            .find(|d| d.id == id)
        else {
            return;
        };
        let span = divider.span;
        let (start, length, gap, pointer) = match divider.split {
            Split::Across => (span.x, span.w, divider.gap.w, at.0),
            Split::Down => (span.y, span.h, divider.gap.h, at.1),
        };
        let room = length - gap;
        if room <= 0.0 {
            return;
        }
        let mut ratio = (pointer - start - gap / 2.0) / room;
        if let Some(snap) = SNAPS
            .iter()
            .copied()
            .filter(|s| (s - ratio).abs() <= SNAP_REACH)
            .min_by(|a, b| (a - ratio).abs().total_cmp(&(b - ratio).abs()))
        {
            ratio = snap;
        }
        let ratio = ratio.clamp(MIN_SIDE, 1.0 - MIN_SIDE);
        if let Some(root) = &mut self.root
            && let Some(r) = root.ratio_mut(id, &mut 0)
        {
            *r = ratio;
        }
    }

    /// Moves the lane `letter` to the `edge` of the lane `onto`'s box: takes it out, then splits
    /// `onto`'s box in two, across for the left and right edges and down for the top and bottom,
    /// `letter` first for the left and top, second for the right and bottom, each half the box.
    ///
    /// Nothing changes when the two are the same lane or either is not in the layout.
    pub fn dock(&mut self, letter: Letter, onto: Letter, edge: Edge) {
        if letter == onto || !self.contains(letter) || !self.contains(onto) {
            return;
        }
        self.remove(letter);
        let (split, letter_first) = match edge {
            Edge::Left => (Split::Across, true),
            Edge::Right => (Split::Across, false),
            Edge::Top => (Split::Down, true),
            Edge::Bottom => (Split::Down, false),
        };
        if let Some(leaf) = self.root.as_mut().and_then(|root| root.leaf_mut(onto)) {
            let old = std::mem::replace(leaf, Node::Lane(letter));
            *leaf = if letter_first {
                Node::split(split, 0.5, Node::Lane(letter), old)
            } else {
                Node::split(split, 0.5, old, Node::Lane(letter))
            };
        }
    }

    /// Swaps the boxes of the lanes `a` and `b`; nothing changes unless both are in the layout.
    pub fn swap(&mut self, a: Letter, b: Letter) {
        if a == b || !self.contains(a) || !self.contains(b) {
            return;
        }
        if let Some(root) = &mut self.root {
            root.swap(a, b);
        }
    }

    /// The shown lane whose box is under the pointer at `at`, on the stage as [`Layout::rects`]
    /// lays it out, and where on it: its [middle](Drop::Middle) when in the middle 40% of the
    /// box each way, else its nearest [edge](Drop::Edge).
    ///
    /// The nearest edge is measured as a share of the box's width or height, so a wide box's
    /// left and right reach as far in as its top and bottom do. `None` off every box, in a gap
    /// included.
    #[must_use]
    pub fn drop_at(
        &self,
        area: FRect,
        shown: impl Fn(Letter) -> bool,
        gap: f32,
        at: (f32, f32),
    ) -> Option<(Letter, Drop)> {
        let (letter, r) = self
            .rects(area, shown, gap)
            .into_iter()
            .find(|(_, r)| holds(*r, at))?;
        let x = (at.0 - r.x) / r.w;
        let y = (at.1 - r.y) / r.h;
        let edge = (1.0 - MIDDLE) / 2.0;
        if (edge..=1.0 - edge).contains(&x) && (edge..=1.0 - edge).contains(&y) {
            return Some((letter, Drop::Middle));
        }
        let sides = [
            (x, Edge::Left),
            (1.0 - x, Edge::Right),
            (y, Edge::Top),
            (1.0 - y, Edge::Bottom),
        ];
        let (_, nearest) = sides
            .into_iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .expect("four sides");
        Some((letter, Drop::Edge(nearest)))
    }

    /// The shapes offered for the lanes `letters`, each with the letters in reading order and
    /// the boxes of each run the same size.
    ///
    /// Up to four lanes it is every shape there is (1 for one lane, 2 for two, 6 for three, 22
    /// for four), counting a run of boxes split the same way once however it nests. Five lanes
    /// or more get a short list: one row, one column, two rows (the top the larger half, so 3
    /// over 2 for five) and two columns (the left the larger half); and six also three rows of
    /// two and three columns of two. The list always starts with one row and then one column; up
    /// to four lanes the shapes split across come next and then those split down, each with its
    /// most boxes first. No lanes, no shapes.
    #[must_use]
    pub fn shapes(letters: &[Letter]) -> Vec<Layout> {
        let shapes: Vec<Shape> = match letters.len() {
            0 => Vec::new(),
            1 => vec![Shape::Lane(letters[0])],
            2..=4 => {
                let mut across = runs(letters, Split::Across);
                let mut down = runs(letters, Split::Down);
                let row = across.remove(0);
                let column = down.remove(0);
                [row, column]
                    .into_iter()
                    .chain(across)
                    .chain(down)
                    .collect()
            }
            n => {
                let larger = n.div_ceil(2);
                let halves = [larger, n - larger];
                let mut shapes = vec![
                    row(letters, Split::Across),
                    row(letters, Split::Down),
                    grid(letters, &halves, Split::Down, Split::Across),
                    grid(letters, &halves, Split::Across, Split::Down),
                ];
                if n == 6 {
                    shapes.push(grid(letters, &[2, 2, 2], Split::Down, Split::Across));
                    shapes.push(grid(letters, &[2, 2, 2], Split::Across, Split::Down));
                }
                shapes
            }
        };
        let mut out: Vec<Layout> = Vec::new();
        for shape in shapes {
            let layout = Layout {
                root: Some(shape.to_node()),
            };
            if !out.iter().any(|l| l.same_shape(&layout)) {
                out.push(layout);
            }
        }
        out
    }

    /// The layout turned with the screen: every split the other way, [across](Split::Across) for
    /// [down](Split::Down) and back, each keeping its ratio, so `A/(B|C)` becomes `A|(B/C)`.
    ///
    /// A compact screen keeps one layout and draws it turned when its stage is taller than wide;
    /// see
    /// [the decision](../../../docs/decisions/interface.md#pockets-lanes-follow-the-full-apps-one-lanes-dialog-up-to-three-lanes-in-a-shape).
    #[must_use]
    pub fn turned(&self) -> Layout {
        Layout {
            root: self.root.as_ref().map(Node::turned),
        }
    }

    /// The shape's name in `locale`, as a list of shapes says it beside its picture: *Side by
    /// side* or *Stacked* for one row or one column; otherwise its rows (or columns) and how
    /// many boxes each holds, a row split again bracketed with its own counts: *Rows: 2 · 1*,
    /// *Columns: 1 · (1 · 2)*. One lane fills the *Whole stage*. Ratios and letters are left
    /// out, as [`Layout::same_shape`] leaves them out. An empty layout is empty text.
    #[must_use]
    pub fn name(&self, locale: Locale) -> String {
        let words = crate::words::messages(locale);
        match self.root.as_ref().map(Node::shape) {
            None => String::new(),
            Some(Shape::Lane(_)) => words.msg("lanes-shape-whole").into_owned(),
            Some(Shape::Run(split, boxes)) => {
                let flat = boxes.iter().all(|b| matches!(b, Shape::Lane(_)));
                let key = match (split, flat) {
                    (Split::Across, true) => return words.msg("lanes-shape-across").into_owned(),
                    (Split::Down, true) => return words.msg("lanes-shape-down").into_owned(),
                    (Split::Across, false) => "lanes-shape-columns",
                    (Split::Down, false) => "lanes-shape-rows",
                };
                let counts = box_counts(&boxes);
                words
                    .msg_with(key, &[("boxes", counts.into())])
                    .into_owned()
            }
        }
    }

    /// The layout as a small picture draws it ([`crate::Lead::Shape`]): each lane's box in unit
    /// rects, 0 to 1 across and down, with no gap between, in reading order.
    #[must_use]
    pub fn picture(&self) -> Vec<(Letter, FRect)> {
        self.rects(FRect::new(0.0, 0.0, 1.0, 1.0), |_| true, 0.0)
    }

    /// Whether the two layouts stand the same lanes in the same boxes, whatever their ratios:
    /// a run of boxes split the same way counts once however it nests, so `A|B|C` is the same
    /// shape as `A|(B|C)`.
    #[must_use]
    pub fn same_shape(&self, other: &Layout) -> bool {
        self.root.as_ref().map(Node::shape) == other.root.as_ref().map(Node::shape)
    }

    /// The layout as text, as [`Layout::parse`] reads it back: `A|(B/(C|D))`.
    ///
    /// `|` splits across and `/` down. Brackets are written only where they are needed: a run of
    /// splits the same way needs none (`A|B|C`). A split whose boxes are not the share they
    /// would have in an even run has its ratio written after its first side, as a whole percent
    /// of the split's box: `A:40|B`, `(A/B):30|C`. Ratios are kept to the nearest percent. An
    /// empty layout is empty text.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        if let Some(root) = &self.root {
            root.write(&mut out);
        }
        out
    }

    /// Reads a layout written as [`Layout::to_text`] writes it.
    ///
    /// Spaces are allowed anywhere, and letters in either case. `|` and `/` read left to right
    /// with the same precedence, brackets grouping, so `A|B/C` is `(A|B)/C`. A split with no
    /// ratio written leaves its run of boxes even, so `A|B|C` is three equal columns.
    ///
    /// # Errors
    ///
    /// A [`LayoutError`] saying what is wrong and where: no lane at all, a letter not A to F or
    /// written twice, a bracket not matched, a ratio not 1 to 99 or with no split after it, a
    /// lane missing, or text left over.
    pub fn parse(text: &str) -> Result<Layout, LayoutError> {
        let mut parser = Parser {
            chars: text.chars().collect(),
            pos: 0,
            seen: [false; Letter::COUNT],
        };
        if parser.peek().is_none() {
            return Err(LayoutError::Empty);
        }
        let root = parser.expr()?;
        match parser.peek() {
            None => Ok(Layout { root: Some(root) }),
            Some((at, ')')) => Err(LayoutError::Unbalanced { at }),
            Some((at, found)) => Err(LayoutError::Trailing { found, at }),
        }
    }
}

/// Reads a layout's text, left to right.
struct Parser {
    /// The text.
    chars: Vec<char>,
    /// Where the next character is.
    pos: usize,
    /// Which letters have been read.
    seen: [bool; Letter::COUNT],
}

impl Parser {
    /// The next character that is not a space, and where it is, without taking it.
    fn peek(&mut self) -> Option<(usize, char)> {
        while self.chars.get(self.pos).is_some_and(|c| c.is_whitespace()) {
            self.pos += 1;
        }
        self.chars.get(self.pos).map(|c| (self.pos, *c))
    }

    /// A run of boxes joined by `|` and `/`, left to right, each perhaps with a ratio after it.
    fn expr(&mut self) -> Result<Node, LayoutError> {
        let mut acc = self.primary()?;
        let mut ratio = self.ratio()?;
        loop {
            let split = match self.peek() {
                Some((_, '|')) => Split::Across,
                Some((_, '/')) => Split::Down,
                _ => break,
            };
            self.pos += 1;
            let second = self.primary()?;
            acc = match ratio {
                Some((r, _)) => Node::split(split, r, acc, second),
                None => Node::even(split, acc, second),
            };
            ratio = self.ratio()?;
        }
        match ratio {
            Some((_, at)) => Err(LayoutError::RatioWithoutSplit { at }),
            None => Ok(acc),
        }
    }

    /// A lane's letter, or a bracketed run.
    fn primary(&mut self) -> Result<Node, LayoutError> {
        match self.peek() {
            None => Err(LayoutError::MissingLane {
                at: self.chars.len(),
            }),
            Some((open, '(')) => {
                self.pos += 1;
                let node = self.expr()?;
                match self.peek() {
                    Some((_, ')')) => {
                        self.pos += 1;
                        Ok(node)
                    }
                    None => Err(LayoutError::Unbalanced { at: open }),
                    Some((at, found)) => Err(LayoutError::Trailing { found, at }),
                }
            }
            Some((at, '|' | '/' | ')' | ':')) => Err(LayoutError::MissingLane { at }),
            Some((at, found)) => {
                let letter = Letter::parse(&found.to_string())
                    .ok_or(LayoutError::UnknownLetter { found, at })?;
                if std::mem::replace(&mut self.seen[letter.index()], true) {
                    return Err(LayoutError::LetterTwice(letter));
                }
                self.pos += 1;
                Ok(Node::Lane(letter))
            }
        }
    }

    /// A ratio, `:` and a whole percent, if one comes next, and where its `:` is.
    fn ratio(&mut self) -> Result<Option<(f32, usize)>, LayoutError> {
        let Some((at, ':')) = self.peek() else {
            return Ok(None);
        };
        self.pos += 1;
        self.peek();
        let start = self.pos;
        while self.chars.get(self.pos).is_some_and(char::is_ascii_digit) {
            self.pos += 1;
        }
        let digits: String = self.chars[start..self.pos].iter().collect();
        match digits.parse::<u32>() {
            Ok(percent) if (1..=99).contains(&percent) => Ok(Some((percent as f32 / 100.0, at))),
            _ => Err(LayoutError::BadRatio { at }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(c: char) -> Letter {
        Letter::parse(&c.to_string()).unwrap()
    }

    fn p(text: &str) -> Layout {
        Layout::parse(text).unwrap()
    }

    fn all(_: Letter) -> bool {
        true
    }

    fn area(w: f32, h: f32) -> FRect {
        FRect::new(0.0, 0.0, w, h)
    }

    fn close(a: FRect, b: FRect) -> bool {
        (a.x - b.x).abs() < 0.01
            && (a.y - b.y).abs() < 0.01
            && (a.w - b.w).abs() < 0.01
            && (a.h - b.h).abs() < 0.01
    }

    fn ratio_of(layout: &Layout, id: usize) -> f32 {
        *layout.clone().root.unwrap().ratio_mut(id, &mut 0).unwrap()
    }

    #[test]
    fn add_halves_the_largest_box_along_its_longer_side_on_a_wide_stage() {
        let wide = (1600.0, 900.0);
        let mut layout = Layout::default();
        assert!(layout.is_empty());
        layout.add(l('A'), wide);
        assert_eq!(layout.to_text(), "A");
        layout.add(l('B'), wide);
        assert_eq!(layout.to_text(), "A|B");
        // A and B are 800 × 900, the same: B, just before C's place, is halved, down as it is
        // taller.
        layout.add(l('C'), wide);
        assert_eq!(layout.to_text(), "A|(B/C)");
        assert_eq!(layout.letters(), vec![l('A'), l('B'), l('C')]);
        // A is now the largest: it is halved, and B and C each move one box on so that D comes
        // last.
        layout.add(l('D'), wide);
        assert_eq!(layout.to_text(), "(A/B)|(C/D)");
        // Adding a lane already there changes nothing.
        layout.add(l('A'), wide);
        assert_eq!(layout.to_text(), "(A/B)|(C/D)");
        assert!(layout.contains(l('D')));
        assert!(!layout.contains(l('E')));
    }

    #[test]
    fn add_on_a_tall_stage_splits_down_and_a_square_box_across() {
        let tall = (900.0, 1600.0);
        let mut layout = Layout::default();
        layout.add(l('A'), tall);
        layout.add(l('B'), tall);
        assert_eq!(layout.to_text(), "A/B");
        layout.add(l('C'), tall);
        assert_eq!(layout.to_text(), "A/(B|C)");
        let mut square = Layout::default();
        square.add(l('A'), (500.0, 500.0));
        square.add(l('B'), (500.0, 500.0));
        assert_eq!(square.to_text(), "A|B");
    }

    #[test]
    fn add_keeps_lanes_in_letter_order_one_of_the_shapes_offered() {
        let wide = (1600.0, 900.0);
        // Stacked on a wide stage, B, just before C's place, is halved across: C stands beside
        // B, not between A and B.
        let mut stacked = p("A/B");
        stacked.add(l('C'), wide);
        assert_eq!(stacked.to_text(), "A/(B|C)");
        let shapes = Layout::shapes(&stacked.letters());
        assert!(shapes.iter().any(|shape| shape.same_shape(&stacked)));
        // A missing letter comes back at its place in the order, not last.
        let mut gap = p("A|C");
        gap.add(l('B'), wide);
        assert_eq!(gap.to_text(), "(A/B)|C");
        // Lanes the person put out of order keep their order, the new lane before the first
        // later letter.
        let mut moved = p("B|A");
        moved.add(l('C'), wide);
        assert_eq!(moved.to_text(), "B|(A/C)");
        // With no lane before its place, the box after it is halved, the new lane on top.
        let mut first = p("C|B");
        first.add(l('A'), wide);
        assert_eq!(first.to_text(), "(A/C)|B");
        // The ratios stay with the boxes: B, the larger, is halved.
        let mut ratios = p("A:30/B");
        ratios.add(l('C'), wide);
        assert_eq!(ratios.to_text(), "A:30/(B|C)");
        // A, the larger, is not beside C's place: it is halved and B moves up beside it.
        let mut moves = p("A:70/B");
        moves.add(l('C'), wide);
        assert_eq!(moves.to_text(), "(A|B):70/C");
    }

    #[test]
    fn remove_lets_the_sibling_take_the_place_and_keeps_other_ratios() {
        let mut layout = p("(A/C):30|B");
        layout.remove(l('C'));
        assert_eq!(layout.to_text(), "A:30|B");
        layout.remove(l('E'));
        assert_eq!(layout.to_text(), "A:30|B");
        layout.remove(l('A'));
        assert_eq!(layout.to_text(), "B");
        layout.remove(l('B'));
        assert!(layout.is_empty());
        assert_eq!(layout.to_text(), "");
    }

    #[test]
    fn a_hidden_lane_closes_up_and_comes_back_where_it_was() {
        let layout = p("A|B|C");
        let stage = area(300.0, 100.0);
        let shown = layout.rects(stage, all, 0.0);
        assert_eq!(shown.len(), 3);
        assert!(close(shown[0].1, FRect::new(0.0, 0.0, 100.0, 100.0)));
        assert!(close(shown[1].1, FRect::new(100.0, 0.0, 100.0, 100.0)));
        assert!(close(shown[2].1, FRect::new(200.0, 0.0, 100.0, 100.0)));
        // Without B, A takes the box A and B shared.
        let hidden = layout.rects(stage, |x| x != l('B'), 0.0);
        assert_eq!(hidden.len(), 2);
        assert!(close(hidden[0].1, FRect::new(0.0, 0.0, 200.0, 100.0)));
        assert!(close(hidden[1].1, FRect::new(200.0, 0.0, 100.0, 100.0)));
        // Shown again, every box is back.
        assert_eq!(layout.rects(stage, all, 0.0), shown);
        // Nothing shown, nothing stands.
        assert!(layout.rects(stage, |_| false, 0.0).is_empty());
    }

    #[test]
    fn rects_leave_a_gap_only_between_shown_halves() {
        let layout = p("A|(B/C)");
        let rects = layout.rects(area(210.0, 110.0), all, 10.0);
        assert!(close(rects[0].1, FRect::new(0.0, 0.0, 100.0, 110.0)));
        assert!(close(rects[1].1, FRect::new(110.0, 0.0, 100.0, 50.0)));
        assert!(close(rects[2].1, FRect::new(110.0, 60.0, 100.0, 50.0)));
        let without_c = layout.rects(area(210.0, 110.0), |x| x != l('C'), 10.0);
        assert!(close(without_c[1].1, FRect::new(110.0, 0.0, 100.0, 110.0)));
    }

    #[test]
    fn dividers_number_the_splits_in_preorder_and_skip_hidden_halves() {
        let layout = p("(A/B)|(C/D)");
        let stage = area(1000.0, 500.0);
        let dividers = layout.dividers(stage, all, 10.0);
        assert_eq!(
            dividers.iter().map(|d| d.id).collect::<Vec<_>>(),
            vec![0, 1, 2]
        );
        assert_eq!(dividers[0].split, Split::Across);
        assert!(close(dividers[0].gap, FRect::new(495.0, 0.0, 10.0, 500.0)));
        assert!(close(dividers[0].span, stage));
        assert_eq!(dividers[2].split, Split::Down);
        assert!(close(
            dividers[2].gap,
            FRect::new(505.0, 245.0, 495.0, 10.0)
        ));
        assert!(close(
            dividers[2].span,
            FRect::new(505.0, 0.0, 495.0, 500.0)
        ));
        let no_c = layout.dividers(stage, |x| x != l('C'), 10.0);
        assert_eq!(no_c.iter().map(|d| d.id).collect::<Vec<_>>(), vec![0, 1]);
        let no_cd = layout.dividers(stage, |x| x != l('C') && x != l('D'), 10.0);
        assert_eq!(no_cd.iter().map(|d| d.id).collect::<Vec<_>>(), vec![1]);
    }

    #[test]
    fn drag_follows_the_pointer_snaps_and_keeps_a_tenth_each_side() {
        let stage = area(1010.0, 100.0);
        let mut layout = p("A|B");
        // The pointer at 0.338 of the room snaps to a third.
        layout.drag(0, (5.0 + 338.0, 50.0), stage, all, 10.0);
        assert!((ratio_of(&layout, 0) - 1.0 / 3.0).abs() < 1e-6);
        // At 0.45, nowhere near a snap, it stays there.
        layout.drag(0, (5.0 + 450.0, 50.0), stage, all, 10.0);
        assert!((ratio_of(&layout, 0) - 0.45).abs() < 1e-4);
        // At 0.73 it snaps to three quarters.
        layout.drag(0, (5.0 + 730.0, 50.0), stage, all, 10.0);
        assert!((ratio_of(&layout, 0) - 0.75).abs() < 1e-6);
        // Past either end it keeps a tenth each side.
        layout.drag(0, (2.0, 50.0), stage, all, 10.0);
        assert!((ratio_of(&layout, 0) - 0.1).abs() < 1e-6);
        layout.drag(0, (2000.0, 50.0), stage, all, 10.0);
        assert!((ratio_of(&layout, 0) - 0.9).abs() < 1e-6);
        // A divider down follows the pointer's height.
        let mut down = p("A/B");
        down.drag(0, (500.0, 26.0), area(100.0, 100.0), all, 0.0);
        assert!((ratio_of(&down, 0) - 0.25).abs() < 1e-6);
        // A divider not on the stage is left alone.
        let mut hidden = p("A|B");
        hidden.drag(0, (100.0, 50.0), stage, |x| x != l('B'), 10.0);
        assert_eq!(hidden, p("A|B"));
        hidden.drag(7, (100.0, 50.0), stage, all, 10.0);
        assert_eq!(hidden, p("A|B"));
    }

    #[test]
    fn drag_sets_the_split_it_names() {
        let mut layout = p("(A/B)|(C/D)");
        let stage = area(1000.0, 1000.0);
        layout.drag(2, (750.0, 250.0), stage, all, 0.0);
        assert_eq!(layout.to_text(), "(A/B)|(C:25/D)");
    }

    #[test]
    fn dock_splits_the_box_on_each_edge() {
        for (edge, text) in [
            (Edge::Left, "A|B"),
            (Edge::Right, "B|A"),
            (Edge::Top, "A/B"),
            (Edge::Bottom, "B/A"),
        ] {
            let mut layout = p("A/B");
            layout.dock(l('A'), l('B'), edge);
            assert_eq!(layout.to_text(), text, "{edge:?}");
        }
        let mut layout = p("A|(B/C)");
        layout.dock(l('A'), l('C'), Edge::Right);
        assert_eq!(layout.to_text(), "B/(C|A)");
    }

    #[test]
    fn dock_onto_itself_or_a_missing_lane_changes_nothing() {
        let mut layout = p("A:30|B");
        layout.dock(l('A'), l('A'), Edge::Left);
        layout.dock(l('E'), l('A'), Edge::Left);
        layout.dock(l('A'), l('E'), Edge::Left);
        assert_eq!(layout, p("A:30|B"));
    }

    #[test]
    fn swap_trades_two_lanes_boxes() {
        let mut layout = p("A:30|(B/C)");
        layout.swap(l('A'), l('C'));
        assert_eq!(layout.to_text(), "C:30|(B/A)");
        layout.swap(l('A'), l('E'));
        assert_eq!(layout.to_text(), "C:30|(B/A)");
    }

    #[test]
    fn drop_at_tells_the_middle_from_the_edges() {
        let layout = p("A|B");
        let stage = area(1000.0, 500.0);
        let at = |x, y| layout.drop_at(stage, all, 0.0, (x, y));
        assert_eq!(at(250.0, 250.0), Some((l('A'), Drop::Middle)));
        assert_eq!(at(750.0, 250.0), Some((l('B'), Drop::Middle)));
        assert_eq!(at(10.0, 250.0), Some((l('A'), Drop::Edge(Edge::Left))));
        assert_eq!(at(490.0, 250.0), Some((l('A'), Drop::Edge(Edge::Right))));
        assert_eq!(at(250.0, 10.0), Some((l('A'), Drop::Edge(Edge::Top))));
        assert_eq!(at(250.0, 490.0), Some((l('A'), Drop::Edge(Edge::Bottom))));
        assert_eq!(at(2000.0, 250.0), None);
        // In the gap between two boxes there is none.
        assert_eq!(layout.drop_at(stage, all, 20.0, (500.0, 250.0)), None);
        // A hidden lane is not dropped on: its neighbor has its room.
        assert_eq!(
            layout.drop_at(stage, |x| x != l('A'), 0.0, (250.0, 250.0)),
            Some((l('B'), Drop::Edge(Edge::Left)))
        );
    }

    #[test]
    fn shapes_are_counted_as_slicing_floorplans() {
        let letters: Vec<Letter> = Letter::ALL.to_vec();
        for (n, count) in [(1, 1), (2, 2), (3, 6), (4, 22)] {
            let shapes = Layout::shapes(&letters[..n]);
            assert_eq!(shapes.len(), count, "{n} lanes");
            for (i, a) in shapes.iter().enumerate() {
                assert_eq!(a.letters(), letters[..n].to_vec());
                for b in &shapes[i + 1..] {
                    assert!(!a.same_shape(b), "{} twice", a.to_text());
                }
            }
        }
        assert!(Layout::shapes(&[]).is_empty());
        let three: Vec<String> = Layout::shapes(&letters[..3])
            .iter()
            .map(Layout::to_text)
            .collect();
        assert_eq!(
            three,
            vec!["A|B|C", "A/B/C", "A|(B/C)", "(A/B)|C", "A/(B|C)", "(A|B)/C"]
        );
    }

    #[test]
    fn shapes_for_five_and_six_lanes_are_a_short_list() {
        let letters: Vec<Letter> = Letter::ALL.to_vec();
        let five: Vec<String> = Layout::shapes(&letters[..5])
            .iter()
            .map(Layout::to_text)
            .collect();
        assert_eq!(
            five,
            vec!["A|B|C|D|E", "A/B/C/D/E", "(A|B|C)/(D|E)", "(A/B/C)|(D/E)"]
        );
        let six: Vec<String> = Layout::shapes(&letters)
            .iter()
            .map(Layout::to_text)
            .collect();
        assert_eq!(
            six,
            vec![
                "A|B|C|D|E|F",
                "A/B/C/D/E/F",
                "(A|B|C)/(D|E|F)",
                "(A/B/C)|(D/E/F)",
                "(A|B)/(C|D)/(E|F)",
                "(A/B)|(C/D)|(E/F)",
            ]
        );
    }

    #[test]
    fn each_shape_offered_has_a_name_of_its_own() {
        let letters: Vec<Letter> = Letter::ALL.to_vec();
        let names = |n: usize| -> Vec<String> {
            Layout::shapes(&letters[..n])
                .iter()
                .map(|shape| shape.name(Locale::English))
                .collect()
        };
        assert_eq!(names(1), vec!["Whole stage"]);
        assert_eq!(names(2), vec!["Side by side", "Stacked"]);
        assert_eq!(
            names(3),
            vec![
                "Side by side",
                "Stacked",
                "Columns: 1 · 2",
                "Columns: 2 · 1",
                "Rows: 1 · 2",
                "Rows: 2 · 1",
            ]
        );
        assert_eq!(
            names(6),
            vec![
                "Side by side",
                "Stacked",
                "Rows: 3 · 3",
                "Columns: 3 · 3",
                "Rows: 2 · 2 · 2",
                "Columns: 2 · 2 · 2",
            ]
        );
        // A column split again says its own rows in brackets.
        assert_eq!(
            p("A|(B/(C|D))").name(Locale::English),
            "Columns: 1 · (1 · 2)"
        );
        // No two shapes offered share a name, whatever the lanes, in every language.
        for &locale in Locale::ALL {
            for n in 1..=letters.len() {
                let shapes = Layout::shapes(&letters[..n]);
                let mut said: Vec<String> = shapes.iter().map(|s| s.name(locale)).collect();
                assert!(said.iter().all(|name| !name.is_empty()));
                said.sort();
                said.dedup();
                assert_eq!(said.len(), shapes.len(), "{n} lanes in {locale:?}");
            }
        }
        // The name is the shape's: its letters and ratios are left out.
        assert_eq!(p("B:30|A").name(Locale::English), "Side by side");
        assert_eq!(Layout::default().name(Locale::English), "");
        assert_eq!(p("A|(B/C)").turned().name(Locale::English), "Rows: 1 · 2");
    }

    #[test]
    fn shapes_have_equal_boxes_in_each_run() {
        let letters: Vec<Letter> = Letter::ALL.to_vec();
        let row = &Layout::shapes(&letters[..4])[0];
        for (_, r) in row.rects(area(400.0, 100.0), all, 0.0) {
            assert!((r.w - 100.0).abs() < 0.01);
        }
        let rows = &Layout::shapes(&letters[..5])[2];
        let rects = rows.rects(area(600.0, 200.0), all, 0.0);
        assert!(close(rects[0].1, FRect::new(0.0, 0.0, 200.0, 100.0)));
        assert!(close(rects[3].1, FRect::new(0.0, 100.0, 300.0, 100.0)));
    }

    #[test]
    fn turned_flips_every_split_and_keeps_the_ratios() {
        assert_eq!(p("A/(B|C)").turned().to_text(), "A|(B/C)");
        assert_eq!(p("A:30|(B:70/C)").turned().to_text(), "A:30/(B:70|C)");
        assert_eq!(p("A|B|C").turned().to_text(), "A/B/C");
        assert_eq!(p("A").turned(), p("A"));
        assert!(Layout::default().turned().is_empty());
        for text in ["A|(B/C)", "(A:40|B)/C", "(A|B)/(C|D):25/E"] {
            let layout = p(text);
            assert_eq!(layout.turned().turned(), layout, "{text} turned twice");
            assert_ne!(layout.turned(), layout, "{text} turned once");
        }
        // Turned, a shape for three lanes is another of the six.
        let letters: Vec<Letter> = Letter::ALL[..3].to_vec();
        let shapes = Layout::shapes(&letters);
        for shape in &shapes {
            assert!(shapes.iter().any(|s| s.same_shape(&shape.turned())));
        }
    }

    #[test]
    fn a_picture_is_the_boxes_in_unit_rects() {
        let picture = p("A:40|(B/C)").picture();
        let letters: Vec<Letter> = picture.iter().map(|&(l, _)| l).collect();
        assert_eq!(letters, Letter::ALL[..3]);
        assert!(close(picture[0].1, FRect::new(0.0, 0.0, 0.4, 1.0)));
        assert!(close(picture[2].1, FRect::new(0.4, 0.5, 0.6, 0.5)));
        assert!(Layout::default().picture().is_empty());
    }

    #[test]
    fn text_round_trips() {
        for text in [
            "A",
            "A|B",
            "A/B",
            "A|B|C",
            "A/B/C",
            "(A/B)|C",
            "A|(B/C)",
            "A|(B/(C|D))",
            "A|(B|C)",
            "A:40|B",
            "(A/B):30|C",
            "A|B:50|C",
            "A:25|B|C",
            "(A|B)/(C|D)/(E|F)",
            "(F|E):70/D",
        ] {
            assert_eq!(p(text).to_text(), text);
        }
        for (text, written) in [
            (" a | b ", "A|B"),
            ("(A|B)|C", "A|B|C"),
            ("((A))", "A"),
            ("A|B/C", "(A|B)/C"),
            ("A : 40 | B", "A:40|B"),
            ("A:50|B", "A|B"),
            ("A|B:67|C", "A|B|C"),
        ] {
            assert_eq!(p(text).to_text(), written, "{text}");
        }
        // A ratio dragged anywhere is kept to the nearest percent.
        let mut layout = p("A|B");
        layout.drag(0, (45.6, 0.0), area(100.0, 100.0), all, 0.0);
        let text = layout.to_text();
        assert_eq!(text, "A:46|B");
        assert_eq!(p(&text).to_text(), text);
    }

    #[test]
    fn a_chain_parses_to_equal_boxes() {
        let rects = p("A|B|C").rects(area(300.0, 30.0), all, 0.0);
        let widths: Vec<f32> = rects.iter().map(|(_, r)| r.w).collect();
        for w in widths {
            assert!((w - 100.0).abs() < 0.01);
        }
        assert_eq!(p("a|b|c"), p("(A|B)|C"));
    }

    #[test]
    fn parse_errors_say_what_is_wrong() {
        let err = |text: &str| Layout::parse(text).unwrap_err();
        assert_eq!(err(""), LayoutError::Empty);
        assert_eq!(err("   "), LayoutError::Empty);
        assert_eq!(err("A|G"), LayoutError::UnknownLetter { found: 'G', at: 2 });
        assert_eq!(err("#"), LayoutError::UnknownLetter { found: '#', at: 0 });
        assert_eq!(err("A|b/a"), LayoutError::LetterTwice(l('A')));
        assert_eq!(err("(A|B"), LayoutError::Unbalanced { at: 0 });
        assert_eq!(err("A|B)"), LayoutError::Unbalanced { at: 3 });
        assert_eq!(err("A:0|B"), LayoutError::BadRatio { at: 1 });
        assert_eq!(err("A:100|B"), LayoutError::BadRatio { at: 1 });
        assert_eq!(err("A:|B"), LayoutError::BadRatio { at: 1 });
        assert_eq!(err("A:40"), LayoutError::RatioWithoutSplit { at: 1 });
        assert_eq!(err("(A:40)|B"), LayoutError::RatioWithoutSplit { at: 2 });
        assert_eq!(err("A|"), LayoutError::MissingLane { at: 2 });
        assert_eq!(err("A||B"), LayoutError::MissingLane { at: 2 });
        assert_eq!(err("()"), LayoutError::MissingLane { at: 1 });
        assert_eq!(err("AB"), LayoutError::Trailing { found: 'B', at: 1 });
        assert_eq!(err("(A B)"), LayoutError::Trailing { found: 'B', at: 3 });
        assert_eq!(err("A|B x"), LayoutError::Trailing { found: 'x', at: 4 });
        assert_eq!(
            err("A|G").to_string(),
            "'G' at character 3 is not a lane: lanes are A to F"
        );
        assert_eq!(
            err("A:100|B").to_string(),
            "the ratio at character 2 must be a whole percent from 1 to 99"
        );
    }

    #[test]
    fn same_shape_ignores_ratios_and_nesting_of_a_run() {
        assert!(p("A:30|B|C").same_shape(&p("A|(B|C)")));
        assert!(p("(A/B):20|C").same_shape(&p("(A/B)|C")));
        assert!(!p("A|B").same_shape(&p("B|A")));
        assert!(!p("A|B").same_shape(&p("A/B")));
        assert!(!p("(A|B)/C").same_shape(&p("A|(B/C)")));
        assert!(Layout::default().same_shape(&Layout::default()));
        assert!(!Layout::default().same_shape(&p("A")));
    }
}
