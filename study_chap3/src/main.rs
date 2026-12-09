
use std::thread;
use futures::executor;



static GENERAL_ERROR_MESSAGE: &str = "General error occurred";

#[derive(Debug)]
struct Data<'lifetime> {
    x: &'lifetime i32,
}

struct Book<'lifetime> {
    title: &'lifetime str,
}

impl<'lifetime> Book<'lifetime> {
    fn title(&self) -> &'lifetime str {
        self.title
    }
}

//明示的アノテーション
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

fn error_message() -> &'static str{
    GENERAL_ERROR_MESSAGE
}

//RAII
struct Droppable;

impl Drop for Droppable {
    fn drop(&mut self) {
        println!("Resource will be released!");
    }
}

struct User {
    //何かしら
}

struct UserId(u32);

struct Db{}

impl Db{
    async fn find_by_user_id(&self, user_id: UserId) -> Option<User> {
        //DB関連接続処理

        return None;
        todo!() //多分後で書かんけど書く！
    }
}
async fn find_user_by_id(db: Db, user_id: UserId) -> Option<User> {
    //dbはデータベースへのアクセスを示すOption<User>を返すものとする
    db.find_by_user_id(user_id).await
}

fn main() {


    //ライフタイム
    let mut x = 5;
    let y = &x;
    //let z = &mut x;
    //dbg!(z);
    dbg!(y);

    
    error_message();

    //RAII
    {
        let d = Droppable;
    }
    println!("THe Droppable should be relesed at the end of block.");
    

    //スレッドを作る
    let makethread = thread::spawn(|| {
        println!("Hello world");
    });
    dbg!(makethread.join());

    let mut makethread2 = Vec::new();

    for x in 0..10 {
        makethread2.push(thread::spawn(move || {
            println!("Hello world:{}",x);
        }));
    }

    for thread in makethread2 {
        let _ = thread.join();
    }

    //Send&Sync
    executor::block_on(find_user_by_id(Db {},UserId(1)));

}