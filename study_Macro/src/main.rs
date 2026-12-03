
//Eqトレイトの導出
#[derive(Eq,PartialEq)]
struct A(i32);

//PartialOrdを実装するためにPartialEqが必要
#[derive(PartialEq,PartialOrd)]
struct B(f32);

//Copyを実装するためにCloneが必要
#[derive(Copy, Clone)]
struct C;

#[derive(Clone)]
struct D;

#[derive(Debug)]
struct E;

#[derive(Default)]
struct F;


fn main() {
    let name: String = "Takashi".to_string();
    let age: i32 = 20;

    //format!は入れられた値をString型にするだけ
    let message = format!("私は{}です。{}歳です。", name, age);
    println!("{}", message);

    let numbers = vec![10, 20, 30];
    println!("{},{:?}",numbers[1],numbers);

    print!("Hello");
    print!("World");

    let numbers2 = vec![10 ,20 , 30 , 40, 50];

    let hp = 100;
    assert!(hp > 0);

    let player_hp = 100;
    let enemy_hp = 50;

    assert_eq!(player_hp,100);
    assert_ne!(enemy_hp,100);

    //トレイトの導出の参考書のほうのやつ

    //Aは一致比較可能
    println!("{:?}",A(0) == A(1));

    //Bは大小比較可能
    println!("{:?}",B(1.0) > B(0.1));

    //Cはmoveではなくcopyされる
    let c0 = C;
    let _c1 = c0;
    let _c2 = c0;

    //DはClone可能
    let d0 = D;
    let _d1 = d0.clone();

    //Eはデバッグプリント可能
    println!("{:?}",E);

    //Fはdefault可能
    let _f = F::default();
}
