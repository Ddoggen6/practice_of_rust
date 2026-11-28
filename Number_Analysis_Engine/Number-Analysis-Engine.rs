use std::io;

fn main() {
    println!("Enter the quantity of numbers that will be acumulated:");
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let count: i32 = input.trim().parse().unwrap();
    let mut sum: i32 = 0;
    let mut average: f64 = 0.0;
    let mut max: i32 = 0;
    let mut minimun: i32 = 0;
    let mut even_odd: i32 = 0;

    println!("Enter the numbers that will be analysed:");

    for _i in 0..count {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        let num: i32 = input.trim().parse().unwrap();

        if count == 0 {
            break;
        }

        if max < num {
            max = num;
        }

        if minimun > num {
            minimun = num;
        }

        if num % 2 == 0 {
            even_odd = num;
        }

        sum = sum + num;
        average = (sum / count).into();
    }
    println!("The results: ");
    println!("{sum}");
    println!("{average}");
    println!("{max}");
    println!("{minimun}");
    println!("{even_odd}");
}
