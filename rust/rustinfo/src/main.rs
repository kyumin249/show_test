// mod variable;
// mod condition;
mod class;
use class::Tourist;
fn main() {
    // condition::controlFlow();
    // variable::variable();
    let countpassenger = 0;
    let mut passenger = Tourist::default();
    let riders =passenger.counterrider(14);
    println!("{riders}명이 오늘 지하철에 탑승했습니다.");
}
