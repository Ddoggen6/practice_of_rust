use std::io;

fn main() {
    println!("Enter the quantity of numbers that will be acumulated:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let count: i32 = input.trim().parse().unwrap();

    if count <= 0 {
        return;
    }

    println!("Enter the numbers that will be analysed:");

    input.clear();
    io::stdin().read_line(&mut input).unwrap();
    let num1: i32 = input.trim().parse().unwrap();

    let mut sum: i32 = num1;
    let mut average: f64 = 0.0;
    let mut max: i32 = num1;
    let mut minimun: i32 = num1;

    let mut even: i32 = 0;
    let mut odd: i32 = 0;

    if num1 % 2 == 0 {
        even += 1;
    } else {
        odd += 1;
    }

    for _i in 0..(count - 1) {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let num: i32 = input.trim().parse().unwrap();

        if num % 2 == 0 {
            even += 1;
        } else {
            odd += 1;
        }

        if max < num {
            max = num;
        }

        if minimun > num {
            minimun = num;
        }

        sum = sum + num;
    }

    average = sum as f64 / count as f64;

    println!("The results: ");
    println!("{sum}");
    println!("{average}");
    println!("{max}");
    println!("{minimun}");
    println!("{even}");
    println!("{odd}");
}
