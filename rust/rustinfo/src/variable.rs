pub fn variable() {
    // 변수 할당하는 법 (불변의)
    let tourist = 25;
    // 바꿀려면 let에 mut를 더해 작성
    // 탬플릿 리터럴: 변수나 표현식을 문자열에 끼워넣는 것 (문자열 보간)
    // 기초 출력: println!()
    println!("오늘 여행객이 {tourist}명만큼 왔습니다.");

    let mut yesttour = 13;
    println!("어제 13시까지 {yesttour}명을 집계를 했으나...");

    yesttour = 9;
    println!("13시 이후에는 오류가 있어 {yesttour}명으로 정정했습니다.");
    // 러스트에서 상수와 변수의 차이는
    // 1. 상수에서는 mut를 사용할 가능성도 없다!
    // 2. 상수는 변수 쉐도잉이 안된다.
    // 3. 상수는 값과 타입이 초기에 정의해야한다.
}