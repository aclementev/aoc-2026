use std::fmt;
use std::ops::{Add, AddAssign, Index, IndexMut, Mul, Neg, Sub};

/// A 2D point. `y` grows downwards, matching how puzzle grids are printed.
///
/// Signed so that stepping off the edge produces a negative coordinate that
/// `Grid::get` rejects, instead of an underflow panic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Pos {
    pub x: i64,
    pub y: i64,
}

impl Pos {
    pub const ORIGIN: Pos = Pos { x: 0, y: 0 };

    pub const fn new(x: i64, y: i64) -> Self {
        Pos { x, y }
    }

    pub fn manhattan(self, other: Pos) -> u64 {
        self.x.abs_diff(other.x) + self.y.abs_diff(other.y)
    }

    pub fn step(self, dir: Dir4) -> Pos {
        self + dir.delta()
    }

    pub fn neighbors4(self) -> impl Iterator<Item = Pos> {
        Dir4::ALL.into_iter().map(move |d| self + d.delta())
    }

    pub fn neighbors8(self) -> impl Iterator<Item = Pos> {
        Dir8::ALL.into_iter().map(move |d| self + d.delta())
    }
}

impl From<(i64, i64)> for Pos {
    fn from((x, y): (i64, i64)) -> Self {
        Pos { x, y }
    }
}

impl Add for Pos {
    type Output = Pos;
    fn add(self, o: Pos) -> Pos {
        Pos::new(self.x + o.x, self.y + o.y)
    }
}

impl AddAssign for Pos {
    fn add_assign(&mut self, o: Pos) {
        *self = *self + o;
    }
}

impl Sub for Pos {
    type Output = Pos;
    fn sub(self, o: Pos) -> Pos {
        Pos::new(self.x - o.x, self.y - o.y)
    }
}

impl Neg for Pos {
    type Output = Pos;
    fn neg(self) -> Pos {
        Pos::new(-self.x, -self.y)
    }
}

impl Mul<i64> for Pos {
    type Output = Pos;
    fn mul(self, k: i64) -> Pos {
        Pos::new(self.x * k, self.y * k)
    }
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dir4 {
    N,
    E,
    S,
    W,
}

impl Dir4 {
    /// Clockwise from north.
    pub const ALL: [Dir4; 4] = [Dir4::N, Dir4::E, Dir4::S, Dir4::W];

    pub const fn delta(self) -> Pos {
        match self {
            Dir4::N => Pos::new(0, -1),
            Dir4::E => Pos::new(1, 0),
            Dir4::S => Pos::new(0, 1),
            Dir4::W => Pos::new(-1, 0),
        }
    }

    pub const fn turn_right(self) -> Dir4 {
        match self {
            Dir4::N => Dir4::E,
            Dir4::E => Dir4::S,
            Dir4::S => Dir4::W,
            Dir4::W => Dir4::N,
        }
    }

    pub const fn turn_left(self) -> Dir4 {
        self.turn_right().turn_right().turn_right()
    }

    pub const fn opposite(self) -> Dir4 {
        self.turn_right().turn_right()
    }

    /// Parses the usual arrow / letter spellings: `^>v<`, `NESW`, `URDL`.
    pub fn from_char(c: char) -> Option<Dir4> {
        match c {
            '^' | 'N' | 'U' => Some(Dir4::N),
            '>' | 'E' | 'R' => Some(Dir4::E),
            'v' | 'S' | 'D' => Some(Dir4::S),
            '<' | 'W' | 'L' => Some(Dir4::W),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dir8 {
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}

impl Dir8 {
    /// Clockwise from north.
    pub const ALL: [Dir8; 8] = [
        Dir8::N,
        Dir8::NE,
        Dir8::E,
        Dir8::SE,
        Dir8::S,
        Dir8::SW,
        Dir8::W,
        Dir8::NW,
    ];

    pub const fn delta(self) -> Pos {
        match self {
            Dir8::N => Pos::new(0, -1),
            Dir8::NE => Pos::new(1, -1),
            Dir8::E => Pos::new(1, 0),
            Dir8::SE => Pos::new(1, 1),
            Dir8::S => Pos::new(0, 1),
            Dir8::SW => Pos::new(-1, 1),
            Dir8::W => Pos::new(-1, 0),
            Dir8::NW => Pos::new(-1, -1),
        }
    }
}

/// Dense, row-major 2D grid.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    cells: Vec<T>,
}

impl<T> Grid<T> {
    pub fn new(width: usize, height: usize, fill: T) -> Self
    where
        T: Clone,
    {
        Grid {
            width,
            height,
            cells: vec![fill; width * height],
        }
    }

    pub fn from_rows(rows: Vec<Vec<T>>) -> Self {
        let height = rows.len();
        let width = rows.first().map_or(0, Vec::len);
        assert!(
            rows.iter().all(|r| r.len() == width),
            "all rows must have the same length"
        );
        Grid {
            width,
            height,
            cells: rows.into_iter().flatten().collect(),
        }
    }

    /// Builds a grid from text, mapping each character through `f`.
    pub fn parse_with(input: &str, mut f: impl FnMut(char) -> T) -> Self {
        let rows = crate::parse::lines(input)
            .map(|line| line.chars().map(&mut f).collect())
            .collect();
        Self::from_rows(rows)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn in_bounds(&self, p: Pos) -> bool {
        p.x >= 0 && p.y >= 0 && (p.x as usize) < self.width && (p.y as usize) < self.height
    }

    fn index_of(&self, p: Pos) -> Option<usize> {
        self.in_bounds(p)
            .then(|| p.y as usize * self.width + p.x as usize)
    }

    fn pos_of(&self, i: usize) -> Pos {
        Pos::new((i % self.width) as i64, (i / self.width) as i64)
    }

    pub fn get(&self, p: Pos) -> Option<&T> {
        self.index_of(p).map(|i| &self.cells[i])
    }

    pub fn get_mut(&mut self, p: Pos) -> Option<&mut T> {
        self.index_of(p).map(|i| &mut self.cells[i])
    }

    /// Writes `value` at `p`, returning `false` if it was out of bounds.
    pub fn set(&mut self, p: Pos, value: T) -> bool {
        match self.get_mut(p) {
            Some(cell) => {
                *cell = value;
                true
            }
            None => false,
        }
    }

    pub fn positions(&self) -> impl Iterator<Item = Pos> + use<T> {
        let (w, h) = (self.width as i64, self.height as i64);
        (0..h).flat_map(move |y| (0..w).map(move |x| Pos::new(x, y)))
    }

    pub fn iter(&self) -> impl Iterator<Item = (Pos, &T)> {
        self.cells
            .iter()
            .enumerate()
            .map(|(i, v)| (self.pos_of(i), v))
    }

    pub fn values(&self) -> impl Iterator<Item = &T> {
        self.cells.iter()
    }

    pub fn find(&self, mut pred: impl FnMut(&T) -> bool) -> Option<Pos> {
        self.cells.iter().position(&mut pred).map(|i| self.pos_of(i))
    }

    pub fn find_all(&self, mut pred: impl FnMut(&T) -> bool) -> impl Iterator<Item = Pos> {
        self.iter().filter(move |(_, v)| pred(v)).map(|(p, _)| p)
    }

    /// Orthogonal neighbours of `p` that lie inside the grid.
    pub fn neighbors4(&self, p: Pos) -> impl Iterator<Item = Pos> {
        p.neighbors4().filter(|n| self.in_bounds(*n))
    }

    /// Orthogonal and diagonal neighbours of `p` that lie inside the grid.
    pub fn neighbors8(&self, p: Pos) -> impl Iterator<Item = Pos> {
        p.neighbors8().filter(|n| self.in_bounds(*n))
    }

    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        self.cells.chunks(self.width)
    }

    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            width: self.width,
            height: self.height,
            cells: self.cells.iter().map(f).collect(),
        }
    }

    pub fn transpose(&self) -> Grid<T>
    where
        T: Clone,
    {
        let cells = (0..self.width)
            .flat_map(|x| (0..self.height).map(move |y| (x, y)))
            .map(|(x, y)| self.cells[y * self.width + x].clone())
            .collect();
        Grid {
            width: self.height,
            height: self.width,
            cells,
        }
    }
}

impl Grid<u8> {
    /// The common case: one ASCII byte per cell.
    pub fn parse(input: &str) -> Self {
        Self::parse_with(input, |c| c as u8)
    }
}

impl<T> Index<Pos> for Grid<T> {
    type Output = T;
    fn index(&self, p: Pos) -> &T {
        self.get(p)
            .unwrap_or_else(|| panic!("{p} out of bounds ({}x{})", self.width, self.height))
    }
}

impl<T> IndexMut<Pos> for Grid<T> {
    fn index_mut(&mut self, p: Pos) -> &mut T {
        let (w, h) = (self.width, self.height);
        self.get_mut(p)
            .unwrap_or_else(|| panic!("{p} out of bounds ({w}x{h})"))
    }
}

/// Prints a grid of bytes/chars as it would appear in the puzzle text, which
/// is the most useful form when debugging a simulation step by step.
impl fmt::Display for Grid<u8> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.rows() {
            writeln!(f, "{}", String::from_utf8_lossy(row))?;
        }
        Ok(())
    }
}

impl fmt::Display for Grid<char> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.rows() {
            writeln!(f, "{}", row.iter().collect::<String>())?;
        }
        Ok(())
    }
}

impl<T: fmt::Debug> fmt::Debug for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Grid {}x{}", self.width, self.height)?;
        for row in self.rows() {
            writeln!(f, "  {row:?}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
..@
@#.
";

    #[test]
    fn parse_and_index() {
        let g = Grid::parse(SAMPLE);
        assert_eq!((g.width(), g.height()), (3, 2));
        assert_eq!(g[Pos::new(2, 0)], b'@');
        assert_eq!(g.get(Pos::new(-1, 0)), None);
        assert_eq!(g.find(|&c| c == b'#'), Some(Pos::new(1, 1)));
    }

    #[test]
    fn neighbors_are_clipped() {
        let g = Grid::parse(SAMPLE);
        assert_eq!(g.neighbors4(Pos::ORIGIN).count(), 2);
        assert_eq!(g.neighbors8(Pos::ORIGIN).count(), 3);
    }

    #[test]
    fn transpose_swaps_axes() {
        let g = Grid::parse(SAMPLE).transpose();
        assert_eq!(g.to_string(), ".@\n.#\n@.\n");
    }

    #[test]
    fn turning() {
        assert_eq!(Dir4::N.turn_right(), Dir4::E);
        assert_eq!(Dir4::N.turn_left(), Dir4::W);
        assert_eq!(Dir4::E.opposite(), Dir4::W);
    }
}
