#[cfg(test)]
mod tests {
    #[test]
    fn example_option_unwrap() {
        // 平民（commoner）们见多识广，收到什么礼物都能应对。
        // 所有礼物都显式地使用 `match` 来处理。
        fn give_commoner(gift: Option<&str>) {
            // 指出每种情况下的做法。
            match gift {
                Some("snake") => println!("Yuck! I'm throwing that snake in a fire."),
                Some(inner) => println!("{}? How nice.", inner),
                None => println!("No gift? Oh well."),
            }
        }

        // 养在深闺人未识的公主见到蛇就会 `panic`（恐慌）。
        // 这里所有的礼物都使用 `unwrap` 隐式地处理。
        fn give_princess(gift: Option<&str>) {
            // `unwrap` 在接收到 `None` 时将返回 `panic`。
            let inside = gift.unwrap();
            if inside == "snake" {
                panic!("AAAaaaaa!!!!");
            }

            println!("I love {}s!!!!!", inside);
        }

        {
            let food = Some("chicken");
            let snake = Some("snake");
            let void = None;

            give_commoner(food);
            give_commoner(snake);
            give_commoner(void);

            let bird = Some("robin");
            // let nothing = None;

            give_princess(bird);
            // give_princess(nothing);
        }
    }

    #[test]
    fn example_question_mark() {
        struct Person {
            job: Option<Job>,
        }

        #[derive(Clone, Copy)]
        struct Job {
            phone_number: Option<PhoneNumber>,
        }

        #[allow(dead_code)]
        #[derive(Clone, Copy)]
        struct PhoneNumber {
            area_code: Option<u8>,
            number: u32,
        }

        impl Person {
            // 获取此人的工作电话号码的区号（如果存在的话）。
            fn work_phone_area_code(&self) -> Option<u8> {
                // 没有`？`运算符的话，这将需要很多的嵌套的 `match` 语句。
                // 这将需要更多代码——尝试自己编写一下，看看哪个更容易。
                self.job?.phone_number?.area_code
            }
        }

        {
            let p = Person {
                job: Some(Job {
                    phone_number: Some(PhoneNumber {
                        area_code: Some(61),
                        number: 439222222,
                    }),
                }),
            };

            assert_eq!(p.work_phone_area_code(), Some(61));
        }
    }

    #[test]
    fn example_map() {
        #![allow(dead_code)]

        #[derive(Debug)]
        enum Food {
            Apple,
            Carrot,
            Potato,
        }

        #[derive(Debug)]
        struct Peeled(Food);
        #[derive(Debug)]
        struct Chopped(Food);
        #[derive(Debug)]
        struct Cooked(Food);

        // 削皮。如果没有食物，就返回 `None`。否则返回削好皮的食物。
        fn peel(food: Option<Food>) -> Option<Peeled> {
            match food {
                Some(food) => Some(Peeled(food)),
                None => None,
            }
        }

        // 切食物。如果没有食物，就返回 `None`。否则返回切好的食物。
        fn chop(peeled: Option<Peeled>) -> Option<Chopped> {
            match peeled {
                Some(Peeled(food)) => Some(Chopped(food)),
                None => None,
            }
        }

        // 烹饪食物。这里，我们使用 `map()` 来替代 `match` 以处理各种情况。
        fn cook(chopped: Option<Chopped>) -> Option<Cooked> {
            chopped.map(|Chopped(food)| Cooked(food))
        }

        // 这个函数会完成削皮切块烹饪一条龙。我们把 `map()` 串起来，以简化代码。
        fn process(food: Option<Food>) -> Option<Cooked> {
            food.map(|f| Peeled(f))
                .map(|Peeled(f)| Chopped(f))
                .map(|Chopped(f)| Cooked(f))
        }

        // 在尝试吃食物之前确认食物是否存在是非常重要的！
        fn eat(food: Option<Cooked>) {
            match food {
                Some(food) => println!("Mmm. I love {:?}", food),
                None => println!("Oh no! It wasn't edible."),
            }
        }

        {
            let apple = Some(Food::Apple);
            let carrot = Some(Food::Carrot);
            let potato = None;

            let cooked_apple = cook(chop(peel(apple)));
            let cooked_carrot = cook(chop(peel(carrot)));

            // 现在让我们试试看起来更简单的 `process()`。
            let cooked_potato = process(potato);

            eat(cooked_apple);
            eat(cooked_carrot);
            eat(cooked_potato);
        }
    }

    #[test]
    fn example_and_then() {
        #![allow(dead_code)]

        #[derive(Debug)]
        enum Food {
            CordonBleu,
            Steak,
            Sushi,
        }
        #[derive(Debug)]
        enum Day {
            Monday,
            Tuesday,
            Wednesday,
        }

        // 我们没有制作寿司所需的原材料（ingredient）（有其他的原材料）。
        fn have_ingredients(food: Food) -> Option<Food> {
            match food {
                Food::Sushi => None,
                _ => Some(food),
            }
        }

        // 我们拥有全部食物的食谱，除了法国蓝带猪排（Cordon Bleu）的。
        fn have_recipe(food: Food) -> Option<Food> {
            match food {
                Food::CordonBleu => None,
                _ => Some(food),
            }
        }

        // 要做一份好菜，我们需要原材料和食谱。
        // 我们可以借助一系列 `match` 来表达这个逻辑：
        fn cookable_v1(food: Food) -> Option<Food> {
            match have_ingredients(food) {
                None => None,
                Some(food) => match have_recipe(food) {
                    None => None,
                    Some(food) => Some(food),
                },
            }
        }

        // 也可以使用 `and_then()` 把上面的逻辑改写得更紧凑：
        fn cookable_v2(food: Food) -> Option<Food> {
            have_ingredients(food).and_then(have_recipe)
        }

        fn eat(food: Food, day: Day) {
            match cookable_v2(food) {
                Some(food) => println!("Yay! On {:?} we get to eat {:?}.", day, food),
                None => println!("Oh no. We don't get to eat on {:?}?", day),
            }
        }

        {
            let (cordon_bleu, steak, sushi) = (Food::CordonBleu, Food::Steak, Food::Sushi);

            eat(cordon_bleu, Day::Monday);
            eat(steak, Day::Tuesday);
            eat(sushi, Day::Wednesday);
        }
    }
}
