use std::io;
mod dotty;

fn main() {
    dotty::connect();
    println!("1: Account Opening");
     println!("2: View All Records");
     println!("3: Update");
     println!("4: Details By Id");
     println!("5: Account History");
     println!("6: Keyboard Select");
      println!("7: Service Not Available");
     

    dotty::start();
    println!("===End Game===");
    println!("Say Bye!");
    let mut gx = String::new();
    io::stdin().read_line(&mut gx).expect("failed to read line");

}
