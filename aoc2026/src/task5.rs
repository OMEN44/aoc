use std::{
    collections::{HashSet, VecDeque},
    time::Instant,
};

pub fn task5(input: String) {
    let v1 = Instant::now();
    let v1_output = task5v1(input.clone(), true);
    let v1_duration = v1.elapsed();
    println!("v1 (task 1) -> {v1_output} ({:?})", v1_duration);

    let v1 = Instant::now();
    let v1_output = task5v1(input, false);
    let v1_duration = v1.elapsed();
    println!("v1 (task 2) -> {v1_output} ({:?})", v1_duration);
}

#[derive(PartialEq, Eq, Hash, Copy, Clone, Debug)]
enum OpType {
    INVALID,
    APPEND,
    MULTIPLY,
    DIVIDE,
    REPLACE,
    OCTAL,
    BACKSPACE,
}

#[derive(Copy, PartialEq, Clone, Eq, Hash, Debug)]
struct Operation {
    op_type: OpType,
    a: i32,
    b: i32,
}

fn to_octal_digits(mut n: i32) -> i32 {
    let mut result = 0;
    let mut multiplier = 1;

    while n != 0 {
        result += (n % 8) * multiplier;
        n /= 8;
        multiplier *= 10;
    }

    return result;
}

fn apply_operation(op: Operation, input: &mut i32) {
    match op.op_type {
        OpType::APPEND => {
            *input *= 10;
            *input += op.a;
        }
        OpType::REPLACE => {
            if *input == 0 {
                *input = if op.a == 0 { op.b } else { 0 };
            } else {
                let mut place = 1;
                let mut output = 0;
                let mut n = *input;

                while n > 0 {
                    let mut digit = n % 10;
                    // println!("\nn: {}, a: {} -> {}", digit, op.a, digit == op.a);
                    if digit == op.a {
                        digit = op.b;
                    }
                    output += digit * place;
                    place *= 10;
                    n /= 10;
                }
                // println!("{output}");

                *input = output;
            }
        }
        OpType::OCTAL => *input = to_octal_digits(*input),
        OpType::BACKSPACE => *input /= 10,
        OpType::DIVIDE => *input /= op.a,
        OpType::MULTIPLY => *input *= op.a,
        OpType::INVALID => (),
    }
}

fn task5v1(input: String, task1: bool) -> i32 {
    let mut count = 0;

    let mut ops: Vec<Operation> = Vec::new();
    let mut op = Operation {
        a: -1,
        b: -1,
        op_type: OpType::INVALID,
    };
    let mut parsing = false;
    for c in input.chars() {
        if c == '[' {
            parsing = true;
            op.op_type = OpType::INVALID;
            op.a = -1;
            op.b = -1;
        } else if c == ']' {
            parsing = false;
            if OpType::INVALID == op.op_type {
                op.op_type = OpType::APPEND;
            }
            ops.push(op);
        }
        if parsing {
            match c {
                '*' => op.op_type = OpType::MULTIPLY,
                '/' => op.op_type = OpType::DIVIDE,
                'o' => op.op_type = OpType::OCTAL,
                'b' => op.op_type = OpType::BACKSPACE,
                '-' => op.op_type = OpType::REPLACE,
                '0'..='9' => {
                    let value = i32::try_from(c.to_digit(10).unwrap()).unwrap();
                    if op.a == -1 {
                        op.a = value;
                    } else {
                        op.b = value;
                    }
                }
                _ => (),
            }
        }
    }

    let mut numbers: HashSet<i32> = HashSet::new();

    if task1 {
        for op1 in &ops {
            for op2 in &ops {
                for op3 in &ops {
                    let mut output = 0;
                    apply_operation(*op1, &mut output);
                    apply_operation(*op2, &mut output);
                    apply_operation(*op3, &mut output);
                    if !numbers.contains(&output) {
                        numbers.insert(output);
                        count += output;
                    }
                }
            }
        }
    } else {
        let mut visited: HashSet<i32> = HashSet::new();
        // current value and next op
        let mut queue: VecDeque<i32> = VecDeque::new();
        visited.insert(0);
        queue.push_back(0);

        while queue.len() > 0 {
            if let Some(current) = queue.pop_front() {
                for op in &ops {
                    let mut next_val = current;

                    apply_operation(*op, &mut next_val);

                    if next_val >= 0 && next_val <= 9999 && !visited.contains(&next_val) {
                        queue.push_back(next_val);
                        visited.insert(next_val);
                    }
                }
            }
        }

        count = visited.iter().sum::<i32>();
    }

    return count;
}
