
struct Person {
    name: String,
    age: u32,
}

impl Person {
    fn say_name(&self) {
        println!("I am {}", self.name);
    }
    fn say_age(&self) {
        println!("I am {} years old", self.age);
    }
}

struct Player {
    name: String,
    hp : i32,

}

impl Player {
    //Player構造体にShowStatusメゾッドをつける
    fn show_status(&self) {
        println!("Player_name:{}",self.name);
        println!("Player_hp:{}",self.hp);
    }

    //ヒールメゾッド
    fn heal_hp(&mut self) {
        self.hp += 10;
    }

    //ダメージメゾッド
    fn take_damage(&mut self, damagenum: i32) {

        //これでも一応０以下にはならない
        if self.hp >= damagenum {
            self.hp -= damagenum;
        }else if self.hp < damagenum {
            self.hp = 0;
        }
        
    }
}

struct Player_2 {
    name: String,
    hp : i32,
    max_hp: i32,
}

impl Player_2 {

    //HPを割合として返す
    fn get_hp_rate(&self) -> f64{

        let nowhp: f64 = self.hp.into();
        let maxhp: f64 = self.max_hp.into();

        let hp_rate = nowhp / maxhp;

        return hp_rate
    }
}

fn main() {
    let p = Person {
        name : String::from("taro"),
        age: 20,
    };

    p.say_name();
    p.say_age();

    let mut player1 = Player {
        name: String::from("takashi"),
        hp: 4545,
    };


    player1.show_status();

    player1.heal_hp();

    player1.show_status();

    player1.take_damage(55);

    player1.show_status();

}
