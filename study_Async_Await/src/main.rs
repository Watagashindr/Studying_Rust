
use futures::executor;
use futures::future::Future;

async fn async_add(left: i32, right: i32) -> i32 {
    return left + right
}

async fn something_great_async_function() -> i32 {
    let ans = async_add(2, 3).await;

    return ans
}

fn something_great_async_function2() -> impl Future<Output = i32> {

    return async {
        let ans = async_add(5,6).await;

        return ans

    }
    
}

fn main() {
    
    let fucking = executor::block_on(something_great_async_function());

    println!("{}",fucking);



}
