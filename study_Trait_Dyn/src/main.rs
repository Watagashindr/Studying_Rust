
struct Dove;
struct Duck;


trait Tweet {
    fn tweet(&self);

    fn tweet_twice(&self) {
        self.tweet();
        self.tweet();
    }

    fn shout(&self) {
        println!("Uooooooooohh!!!!");
    }
}


impl Tweet for Dove {
    fn tweet(&self) {
        println!("Coo!");
    }
}

impl Tweet for Duck {
    fn tweet(&self) {
        println!("Quack!");
    }
}

fn make_tuple<T, S>(t: T, s: S) -> (T,S) {
    (t, s)
}

fn fuck<A: std::ops::Add<Output = A>>(a:A , b:A ) -> A{
       return a + b
}

fn main() {
    //静的ディスパッチ
    let dove = Dove{};
    dove.tweet();
    dove.tweet_twice();
    dove.shout();

    let duck = Duck {};

    //動的ディスパッチ
    let bird_vec: Vec<Box<dyn Tweet>> = vec![Box::new(dove), Box::new(duck)];
    for bird in bird_vec{
        bird.tweet();
    }



    println!("{:?}",fuck(3,7));


}
