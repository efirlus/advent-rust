use std::fs;
use advent_rust::디스크_조각모음;


fn main() {
    println!("{}", 디스크_조각모음::컴퓨터가_너무_느려요(&파일읽기(9)));
}

fn 파일읽기(날짜:i32) -> String {
    let 파일경로:String = format!("{:02}/{:02}-input.md", 날짜, 날짜);
    let 내용 = fs::read_to_string(파일경로)
        .expect("파일이 읽히지 않아!");
    
    // return 내용;
}
