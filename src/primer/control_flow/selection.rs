#[cfg(test)]
mod tests {
    #[test]
    fn example_if_else() {
        let n = 5;

        if n < 0 {
            print!("{} is negative", n);
        } else if n > 0 {
            print!("{} is positive", n);
        } else {
            print!("{} is zero", n);
        }

        let big_n = if n < 10 && n > -10 {
            println!(", and is a small number, increase ten-fold");

            // 这个表达式返回一个 `i32` 类型。
            10 * n
        } else {
            println!(", and is a big number, half the number");

            // 这个表达式也必须返回一个 `i32` 类型。
            n / 2
            // 试一试 ^ 试着加上一个分号来结束这条表达式。
        };
        // ^ 不要忘记在这里加上一个分号！所有的 `let` 绑定都需要它。

        println!("{} -> {}", n, big_n);
    }

    #[test]
    fn example_if_let() {
        // 在一些场合下，用 match 匹配枚举类型并不优雅。比如：
        {
            // 将 `optional` 定为 `Option<i32>` 类型
            let optional = Some(7);

            match optional {
                Some(i) => {
                    println!("This is a really long string and `{:?}`", i);
                    // ^ 行首需要 2 层缩进。这里从 optional 中解构出 `i`。
                    // 译注：正确的缩进是好的，但并不是 “不缩进就不能运行” 这个意思。
                }
                _ => {}
                // ^ 必须有，因为 `match` 需要覆盖全部情况。不觉得这行很多余吗？
            };
        }
        // if let 在这样的场合要简洁得多，并且允许指明数种失败情形下的选项：
        {
            // 全部都是 `Option<i32>` 类型
            let number = Some(7);
            let letter: Option<i32> = None;
            let emoticon: Option<i32> = None;

            // `if let` 结构读作：若 `let` 将 `number` 解构成 `Some(i)`，则执行
            // 语句块（`{}`）
            if let Some(i) = number {
                println!("Matched {:?}!", i);
            }

            // 如果要指明失败情形，就使用 else：
            if let Some(i) = letter {
                println!("Matched {:?}!", i);
            } else {
                // 解构失败。切换到失败情形。
                println!("Didn't match a number. Let's go with a letter!");
            };

            // 提供另一种失败情况下的条件。
            let i_like_letters = false;

            if let Some(i) = emoticon {
                println!("Matched {:?}!", i);
            // 解构失败。使用 `else if` 来判断是否满足上面提供的条件。
            } else if i_like_letters {
                println!("Didn't match a number. Let's go with a letter!");
            } else {
                // 条件的值为 false。于是以下是默认的分支：
                println!("I don't like letters. Let's go with an emoticon :)!");
            };
        }
    }

    #[test]
    fn example_match() {
        let number = 13;
        // 试一试 ^ 将不同的值赋给 `number`

        println!("Tell me about {}", number);
        match number {
            // 匹配单个值
            1 => println!("One!"),
            // 匹配多个值
            2 | 3 | 5 | 7 | 11 => println!("This is a prime"),
            // 试一试 ^ 将 13 添加到质数列表中
            // 匹配一个闭区间范围
            13..=19 => println!("A teen"),
            // 处理其他情况
            _ => println!("Ain't special"),
            // 试一试 ^ 注释掉这个总括性的分支
        }

        let boolean = true;
        // match 也是一个表达式
        let binary = match boolean {
            // match 分支必须覆盖所有可能的值
            false => 0,
            true => 1,
            // 试一试 ^ 将其中一条分支注释掉
        };

        println!("{} -> {}", boolean, binary);
    }

    #[test]
    fn example_destructure_tuple() {
        let triple = (0, -2, 3);
        // 试一试 ^ 将不同的值赋给 `triple`

        println!("Tell me about {:?}", triple);
        // match 可以解构一个元组
        match triple {
            // 解构出第二个和第三个元素
            (0, y, z) => println!("First is `0`, `y` is {:?}, and `z` is {:?}", y, z),
            (1, ..) => println!("First is `1` and the rest doesn't matter"),
            // `..` 可用来忽略元组的其余部分
            _ => println!("It doesn't matter what they are"),
            // `_` 表示不将值绑定到变量
        }
    }

    #[test]
    fn example_destructure_enum() {
        // 需要 `allow` 来消除警告，因为只使用了枚举类型的一种取值。
        #[allow(dead_code)]
        enum Color {
            // 这三个取值仅由它们的名字（而非类型）来指定。
            Red,
            Blue,
            Green,
            // 这些则把 `u32` 元组赋予不同的名字，以色彩模型命名。
            RGB(u32, u32, u32),
            HSV(u32, u32, u32),
            HSL(u32, u32, u32),
            CMY(u32, u32, u32),
            CMYK(u32, u32, u32, u32),
        }

        {
            let color = Color::RGB(122, 17, 40);
            // 试一试 ^ 将不同的值赋给 `color`

            println!("What color is it?");
            // 可以使用 `match` 来解构 `enum`。
            match color {
                Color::Red => println!("The color is Red!"),
                Color::Blue => println!("The color is Blue!"),
                Color::Green => println!("The color is Green!"),
                Color::RGB(r, g, b) => println!("Red: {}, green: {}, and blue: {}!", r, g, b),
                Color::HSV(h, s, v) => println!("Hue: {}, saturation: {}, value: {}!", h, s, v),
                Color::HSL(h, s, l) => println!("Hue: {}, saturation: {}, lightness: {}!", h, s, l),
                Color::CMY(c, m, y) => println!("Cyan: {}, magenta: {}, yellow: {}!", c, m, y),
                Color::CMYK(c, m, y, k) => println!(
                    "Cyan: {}, magenta: {}, yellow: {}, key (black): {}!",
                    c, m, y, k
                ),
                // 不需要其它分支，因为所有的情形都已覆盖
            }
        }
    }

    #[test]
    fn example_match_guard() {
        let pair = (2, -2);
        // 试一试 ^ 将不同的值赋给 `pair`

        println!("Tell me about {:?}", pair);
        match pair {
            (x, y) if x == y => println!("These are twins"),
            // ^ `if` 条件部分是一个卫语句
            (x, y) if x + y == 0 => println!("Antimatter, kaboom!"),
            (x, _) if x % 2 == 1 => println!("The first one is odd"),
            _ => println!("No correlation..."),
        }
    }
}
