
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
        let ans2 = async_add(44,22).await;

        return ans + ans2

    }
    
}

async fn print_result(value: i32) {
    println!("{}",value);
}   

async fn calculate() -> i32 {
    let add1 = async_add(2,3).await;
    print_result(add1);
    let add2 = async_add(3,4).await;
    print_result(add2).await;
    async_add(add1, add2).await
}


fn move_to_async_block() -> impl Future<Output = ()> {
    let outside_variable = "this is outside".to_string();

    async move {
        println!("{}",outside_variable);
    }
}

async fn some_great_function(arg: &i32) -> i32 {
    *arg
}

fn main() {
    
    let fucking = executor::block_on(something_great_async_function());

    println!("{}",fucking);

    let fucking2 = executor::block_on(something_great_async_function2());

    println!("{}",fucking2);

    executor::block_on(calculate());

    move_to_async_block();
}
