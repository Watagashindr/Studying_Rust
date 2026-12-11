
use study_CrateModule::module_a;
use study_CrateModule::module_b::module_c;

fn main() {
    module_fuck::calc();
    module_a::module_a::calc();
    module_c::module_c::calcC();
}

mod module_fuck {
    pub fn calc() {
        println!("FUCK!!");
    }
}
