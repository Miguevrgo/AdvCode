use std::collections::HashMap;

enum Op<'a> {
    Num(i64),
    Op(&'a str, char, &'a str),
}

fn calc_value(map: &HashMap<&str, Op>, target: &str) -> Option<i64> {
    Some(match map.get(target)? {
        Op::Num(x) => *x,
        Op::Op(left, '*', right) => calc_value(map, left)? * calc_value(map, right)?,
        Op::Op(left, '-', right) => calc_value(map, left)? - calc_value(map, right)?,
        Op::Op(left, '+', right) => calc_value(map, left)? + calc_value(map, right)?,
        Op::Op(left, '/', right) => calc_value(map, left)? / calc_value(map, right)?,
        _ => unreachable!(),
    })
}

fn solve_humn(map: &HashMap<&str, Op>, target: &str, value: i64) -> i64 {
    if target == "humn" {
        return value;
    }

    let Op::Op(left, op, right) = map[target] else {
        unreachable!()
    };

    let (next, value) = match (calc_value(map, left), op, calc_value(map, right)) {
        (None, '+', Some(b)) => (left, value - b),
        (None, '-', Some(b)) => (left, value + b),
        (None, '*', Some(b)) => (left, value / b),
        (None, '/', Some(b)) => (left, value * b),
        (Some(a), '+', None) => (right, value - a),
        (Some(a), '-', None) => (right, a - value),
        (Some(a), '*', None) => (right, value / a),
        (Some(a), '/', None) => (right, a / value),
        _ => unreachable!(),
    };
    solve_humn(map, next, value)
}

pub fn run() {
    let input = include_str!("../input/day21.txt");
    let mut map = input
        .lines()
        .map(|l| {
            let (tag, right_side) = l.split_once(": ").expect(l);
            if let Some((left, rest)) = right_side.split_once(' ') {
                let (op, right) = rest.split_once(' ').unwrap();
                (tag, Op::Op(left, op.parse().unwrap(), right))
            } else {
                (tag, Op::Num(right_side.parse().unwrap()))
            }
        })
        .collect::<HashMap<_, _>>();

    let p1 = calc_value(&map, "root").unwrap();

    map.remove("humn");
    let Op::Op(a, _, b) = map["root"] else {
        unreachable!()
    };
    let p2 = match calc_value(&map, a) {
        Some(value) => solve_humn(&map, b, value),
        None => solve_humn(&map, a, calc_value(&map, b).unwrap()),
    };
    println!("Part 1: {p1} Part 2: {p2}");
}
