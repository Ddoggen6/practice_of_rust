use std::io;

fn is_valid(username: String, password: String) -> bool {

    
    
    if username == "admin"{
        return true;
    } else if username == "user" && password != "qweasd"{
        return false;
    }else if username == "user" && password == "qweasd"{
        return true;
    } 
    else {
        return false;
    }


}

fn main() {
    println!("Enter a username and a password:");
    let mut input_user = String::new();
    let mut input_pass = String::new();
    io::stdin().read_line(&mut input_user).unwrap();
    io::stdin().read_line(&mut input_pass).unwrap();

    let user: String = input_user.trim().parse().unwrap();
    let pass: String = input_pass.trim().parse().unwrap();
    let res = is_valid(user, pass);
    println!("{}", res);
}
