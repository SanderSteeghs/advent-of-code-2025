use std::cmp::Reverse;

pub struct Input {
    rects: Vec<Rect>,
    poly: Poly,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Point {
    x: i64,
    y: i64,
}

pub struct Segment {
    p0: Point,
    p1: Point,
}

#[derive(Clone)]
pub struct Rect {
    p0: Point,
    p1: Point,
    size: u64,
}

pub struct Poly {
    segments: Vec<Segment>,
}

impl Segment {
    fn intersects(&self, other: &Segment) -> bool {
        fn ccw(a: &Point, b: &Point, c: &Point) -> bool {
            (c.y - a.y) * (b.x - a.x) >= (b.y - a.y) * (c.x - a.x)
        }

        // we allow for overlap
        if self.p0 == other.p0 || self.p0 == other.p1 || self.p1 == other.p0 || self.p1 == other.p1
        {
            return false;
        }

        // check if 2 lines overlap
        ccw(&self.p0, &other.p0, &other.p1) != ccw(&self.p1, &other.p0, &other.p1)
            && ccw(&self.p0, &self.p1, &other.p0) != ccw(&self.p0, &self.p1, &other.p1)
    }
}

impl Rect {
    fn diagonals(&self) -> [Segment; 2] {
        [
            Segment {
                p0: self.p0,
                p1: self.p1,
            },
            Segment {
                p0: Point {
                    x: self.p0.x,
                    y: self.p1.y,
                },
                p1: Point {
                    x: self.p1.x,
                    y: self.p0.y,
                },
            },
        ]
    }
}

impl Poly {
    fn contains(&self, rect: &Rect) -> bool {
        !rect
            .diagonals()
            .into_iter()
            .any(|d| self.segments.iter().any(|s| s.intersects(&d)))
    }
}

pub fn parse(input: &str) -> Input {
    let points: Vec<Point> = input
        .lines()
        .map(|line| {
            let (x, y) = line.split_once(',').unwrap();
            Point {
                x: x.parse().unwrap(),
                y: y.parse().unwrap(),
            }
        })
        .collect();

    let first = points.first().unwrap();
    let last = points.last().unwrap();
    let mut segments: Vec<Segment> = points
        .windows(2)
        .map(|w| Segment { p0: w[0], p1: w[1] })
        .collect();

    // close polygon
    segments.push(Segment {
        p0: *last,
        p1: *first,
    });

    let poly = Poly { segments };

    let mut rects = Vec::new();
    for i in 0..points.len() {
        let p0 = points[i];
        for p1 in points.iter().cloned().skip(i + 1) {
            let xsize = p0.x.abs_diff(p1.x) + 1;
            let ysize = p0.y.abs_diff(p1.y) + 1;
            let size = xsize * ysize;

            rects.push(Rect { p0, p1, size })
        }
    }

    Input { rects, poly }
}

pub fn part1(input: &Input) -> u64 {
    input.rects.iter().map(|rect| rect.size).max().unwrap()
}

pub fn part2(input: &Input) -> u64 {
    let mut rects = input.rects.clone();
    rects.sort_unstable_by_key(|rect| Reverse(rect.size));

    for rect in rects {
        if input.poly.contains(&rect) {
            return rect.size;
        }
    }

    0
}
