const MAX_ORDER_QUANTITY: u32 = 1_000_000;
use std::io;
fn main() {
    println!("==============================");
    println!("Rust Matching Engine");
    println!("Version: 0.1.0");
    println!("Status: Initialized");
    println!("==============================");
    loop{
    println!("Enter an orderID");
    let mut order = String::new();
    io::stdin().read_line(&mut order).expect("Failed to read orderid");
    //println!("OrderID: {}", order.trim().parse::<u32>().expect("Invalid orderID"));
    //never saved OrderID as an integer
    if order.trim() == "exit"
    {
        println!("Exiting the program");
        break;
    }
    let order : u64 = match order.trim().parse(){
        Ok(num) => num,
        Err(x) => {
            println!("Invalid OrderID : {}", x );
            continue;
        }
    }; 
    if order == 0 {
        println!("OrderID cannot be zero");
        continue;
    }
    println!("OrderID: {}", order);
    println!("Enter price");
    let mut price = String::new();
    io::stdin().read_line(&mut price).expect("Failed to read price");
    let price : u64 = match price.trim().parse()
    {
        Ok(num) => num,
        Err(x) => {
            println!("Invalid Price : {}", x );
            continue;
        }
    }; 
    if price == 0 {
        println!("Price cannot be zero");
        continue;
    }
    println!("Price: {}", price);

    println!("Enter an Quantity");
    let mut quantity = String::new();
    io::stdin().read_line(&mut quantity).expect("Failed to read quantity");
    let quantity : u32 = match quantity.trim().parse()
    {
        Ok(num) => num,
        Err(x) => {
            println!("Invalid Quantity : {}", x );
            continue;
        }
    }; 
    if quantity > MAX_ORDER_QUANTITY || quantity == 0
    {
        println!("Quantity is too large, max is {}", MAX_ORDER_QUANTITY);
        continue;
    }
    println!("Quantity: {}", quantity);
    let product : u64= price * quantity as u64;
    println!("Product: {}", product);
    println!("==============================");
    println!("Start next order");
}
}
