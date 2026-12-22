pub fn controlFlow() {
    // if문은 만약 조건을 만족하면, 이 코드를 실행하고, 그렇지 않다면
    // 크드를 실행하지 않는다.
    let tourist = 20;
    if tourist < 30 {
        println!("{tourist}명이므로 해당하는 조건에 만족하지 않았습니다.");
    } else {
        println!("해당 조건에 만족하였습니다.")
    }
    // loop: 해당 조건이 만족할 때까지 멈추지 않는 것 
    let mut counter = 0;

    let tentour = loop {
        counter += 1;

        if counter == 10 {
            break counter * 2;
        }
    };

    println!("10일동안 여행객은 {tentour}명이 갔다왔습니다.");
}