
use study_CrateModule::module_a;

fn main() {
    module_fuck::calc();
    module_a::module_a::calc();
}

mod module_fuck {
    pub fn calc() {
        println!("FUCK!!");
    }
}
