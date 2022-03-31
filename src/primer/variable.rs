pub mod boolean;

pub mod number;

pub mod char;

pub mod string;

pub mod array;

pub mod vector;

pub mod tuple;

pub mod custom;

pub mod conversion;

#[cfg(test)]
mod tests {
    #[test]
    fn example_variable() {
        let an_integer = 1u32;
        let a_boolean = true;
        let unit = ();

        // 将 `an_integer` 复制到 `copied_integer`
        let copied_integer = an_integer;

        println!("An integer: {:?}", copied_integer);
        println!("A boolean: {:?}", a_boolean);
        println!("Meet the unit value: {:?}", unit);

        // let noisy_unused_variable = 2u32;
        // 改正 ^ 在变量名前加上下划线以消除警告

        // 编译器会对未使用的变量绑定产生警告；可以给变量名加上下划线前缀来消除警告。
        let _unused_variable = 3u32;
    }

    #[test]
    fn example_mut() {
        let _immutable_binding = 1;
        let mut mutable_binding = 1;

        println!("Before mutation: {}", mutable_binding);

        // 正确代码
        mutable_binding += 1;

        println!("After mutation: {}", mutable_binding);

        // 错误！
        // _immutable_binding += 1;
        // 改正 ^ 将此行注释掉
    }

    #[test]
    fn example_scope() {
        // 此绑定生存于 main 函数中
        let long_lived_binding = 1;

        // 这是一个代码块，比 main 函数拥有更小的作用域
        {
            // 此绑定只存在于本代码块
            let short_lived_binding = 2;

            println!("inner short: {}", short_lived_binding);

            // 此绑定*遮蔽*了外面的绑定
            let long_lived_binding = 5_f32;

            println!("inner long: {}", long_lived_binding);
        }
        // 代码块结束

        // 报错！`short_lived_binding` 在此作用域上不存在
        // println!("outer short: {}", short_lived_binding);
        // 改正 ^ 注释掉这行

        println!("outer long: {}", long_lived_binding);

        // 此绑定同样*遮蔽*了前面的绑定
        let long_lived_binding = 'a';

        println!("outer long: {}", long_lived_binding);
    }

    #[test]
    fn example_declare() {
        // 声明一个变量绑定
        let a_binding;

        {
            let x = 2;

            // 初始化一个绑定
            a_binding = x * x;
        }

        println!("a binding: {}", a_binding);

        let another_binding;

        // 报错！使用了未初始化的绑定
        // println!("another binding: {}", another_binding);
        // 改正 ^ 注释掉此行

        another_binding = 1;

        println!("another binding: {}", another_binding);
    }

    #[test]
    fn example_freeze() {
        let mut _mutable_integer = 7i32;

        {
            // 被不可变的 `_mutable_integer` 遮蔽
            let _mutable_integer = _mutable_integer;

            // 报错！`_mutable_integer` 在本作用域被冻结
            // _mutable_integer = 50;
            // 改正 ^ 注释掉上面这行

            // `_mutable_integer` 离开作用域
        }

        // 正常运行！ `_mutable_integer` 在这个作用域没有冻结
        _mutable_integer = 3;
    }

    #[test]
    fn example_literal() {
        // 带后缀的字面量，其类型在初始化时已经知道了。
        let x = 1u8;
        let y = 2u32;
        let z = 3f32;

        // 无后缀的字面量，其类型取决于如何使用它们。
        let i = 1;
        let f = 1.0;

        // `size_of_val` 返回一个变量所占的字节数
        println!("size of `x` in bytes: {}", std::mem::size_of_val(&x));
        println!("size of `y` in bytes: {}", std::mem::size_of_val(&y));
        println!("size of `z` in bytes: {}", std::mem::size_of_val(&z));
        println!("size of `i` in bytes: {}", std::mem::size_of_val(&i));
        println!("size of `f` in bytes: {}", std::mem::size_of_val(&f));
    }

    #[test]
    fn example_inference() {
        // 因为有类型说明，编译器知道 `elem` 的类型是 u8。
        let elem = 5u8;

        // 创建一个空向量（vector，即不定长的，可以增长的数组）。
        let mut vec = Vec::new();
        // 现在编译器还不知道 `vec` 的具体类型，只知道它是某种东西构成的向量（`Vec<_>`）

        // 在向量中插入 `elem`。
        vec.push(elem);
        // 啊哈！现在编译器知道 `vec` 是 u8 的向量了（`Vec<u8>`）。
        // 试一试 ^ 注释掉 `vec.push(elem)` 这一行。

        println!("{:?}", vec);
    }

    #[test]
    fn example_alia() {
        // `NanoSecond` 是 `u64` 的新名字。
        type NanoSecond = u64;
        type Inch = u64;

        // 通过这个属性屏蔽警告。
        #[allow(non_camel_case_types)]
        type u64_t = u64;
        // 试一试 ^ 移除上面那个属性

        // `NanoSecond` = `Inch` = `u64_t` = `u64`.
        let nanoseconds: NanoSecond = 5 as u64_t;
        let inches: Inch = 2 as u64_t;

        // 注意类型别名*并不能*提供额外的类型安全，因为别名*并不是*新的类型。
        println!(
            "{} nanoseconds + {} inches = {} unit?",
            nanoseconds,
            inches,
            nanoseconds + inches
        );
    }
}
