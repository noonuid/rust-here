#[allow(unused)]
fn give_princess(gift: &str) {
    // 公主讨厌蛇，所以如果公主表示厌恶的话我们要停止！
    if gift == "snake" {
        panic!("AAAaaaaa!!!!");
    }

    println!("I love {}s!!!!!", gift);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_panic_good() {
        give_princess("teddy bear");
    }

    #[test]
    #[should_panic]
    fn example_panic_bad() {
        give_princess("snake");
    }
}
