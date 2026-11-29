
fn main() {
    let name: String = "Takashi".to_string();
    let age: i32 = 20;

    //format!は入れられた値をString型にするだけ
    let message = format!("私は{}です。{}歳です。", name, age);

    println!("{}", message);
}
