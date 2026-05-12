use std::io;

struct Bill {
    name: String,
    amount: f64,
}

fn main() {
    let mut bills: Vec<Bill> = Vec::new();

    loop {
        println!("");
        println!("Bill Manager");
        println!("1. Add Bill");
        println!("2. View Bills");
        println!("3. Remove Bill");
        println!("4. Edit Bill");
        println!("5. Exit");

        let mut choice = String::new();

        io::stdin().read_line(&mut choice).expect("error");

        if choice.trim() == "1" {
            add_bill(&mut bills);
        } 
        else if choice.trim() == "2" {
            view_bills(&bills);
        } 
        else if choice.trim() == "3" {
            remove_bill(&mut bills);
        } 
        else if choice.trim() == "4" {
            edit_bill(&mut bills);
        } 
        else if choice.trim() == "5" {
            println!("Exiting...");
            break;
        } 
        else {
            println!("Wrong choice");
        }
    }
}

fn add_bill(bills: &mut Vec<Bill>) {

    let mut name = String::new();

    println!("Type bill name:");

    io::stdin().read_line(&mut name).expect("error");


    let mut amount_input = String::new();

    println!("Type amount:");

    io::stdin().read_line(&mut amount_input).expect("error");

    let amount: f64 = amount_input.trim().parse().unwrap_or(0.0);

    let new_bill = Bill {
        name: name.trim().to_string(),
        amount: amount,
    };

    bills.push(new_bill);

    println!("Bill added");
}

fn view_bills(bills: &Vec<Bill>) {

    if bills.len() == 0 {
        println!("No bills");
    } 
    else {

        let mut i = 0;

        while i < bills.len() {

            println!(
                "{} - {} : ${}",
                i + 1,
                bills[i].name,
                bills[i].amount
            );

            i += 1;
        }
    }
}

fn remove_bill(bills: &mut Vec<Bill>) {

    view_bills(bills);

    if bills.len() == 0 {
        return;
    }

    let mut number = String::new();

    println!("Choose number to remove:");

    io::stdin().read_line(&mut number).expect("error");

    let number: usize = number.trim().parse().unwrap_or(0);

    if number > 0 && number <= bills.len() {

        bills.remove(number - 1);

        println!("Removed");
    } 
    else {
        println!("Invalid");
    }
}

fn edit_bill(bills: &mut Vec<Bill>) {

    view_bills(bills);

    if bills.len() == 0 {
        return;
    }

    let mut choice = String::new();

    println!("Pick bill number or type b to go back");

    io::stdin().read_line(&mut choice).expect("error");

    if choice.trim() == "b" {
        return;
    }

    let index: usize = choice.trim().parse().unwrap_or(0);

    if index == 0 || index > bills.len() {
        println!("Wrong number");
        return;
    }

    let mut new_name = String::new();

    println!("New name:");

    io::stdin().read_line(&mut new_name).expect("error");

    let mut new_amount = String::new();

    println!("New amount:");

    io::stdin().read_line(&mut new_amount).expect("error");

    bills[index - 1].name = new_name.trim().to_string();

    bills[index - 1].amount = new_amount.trim().parse().unwrap_or(0.0);

    println!("Updated");
}