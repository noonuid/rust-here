#[cfg(test)]
mod tests {
    #[test]
    fn example_clone() {
        // 不含资源的单元结构体
        #[derive(Debug, Clone, Copy)]
        struct Nil;

        // 一个包含资源的结构体，它实现了 `Clone` trait
        #[allow(dead_code)]
        #[derive(Clone, Debug)]
        struct Pair(Box<i32>, Box<i32>);

        {
            // 实例化 `Nil`
            let nil = Nil;
            // 复制 `Nil`，没有资源用于移动（move）
            let copied_nil = nil;

            // 两个 `Nil` 都可以独立使用
            println!("original: {:?}", nil);
            println!("copy: {:?}", copied_nil);

            // 实例化 `Pair`
            let pair = Pair(Box::new(1), Box::new(2));
            println!("original: {:?}", pair);

            // 将 `pair` 绑定到 `moved_pair`，移动（move）了资源
            let moved_pair = pair;
            println!("copy: {:?}", moved_pair);

            // 报错！`pair` 已失去了它的资源。
            //println!("original: {:?}", pair);
            // 试一试 ^ 取消此行注释。

            // 将 `moved_pair`（包括其资源）克隆到 `cloned_pair`。
            let cloned_pair = moved_pair.clone();
            // 使用 std::mem::drop 来销毁原始的 pair。
            drop(moved_pair);

            // 报错！`moved_pair` 已被销毁。
            //println!("copy: {:?}", moved_pair);
            // 试一试 ^ 将此行注释掉。

            // 由 .clone() 得来的结果仍然可用！
            println!("clone: {:?}", cloned_pair);

            // * can be removed
            // use std::sync::atomic::AtomicBool;
            // use std::sync::atomic::Ordering;
            // use std::sync::Arc;
            // let original_arc = Arc::new(AtomicBool::new(false));

            // let arc_one = original_arc.clone();
            // arc_one.store(true, Ordering::SeqCst);

            // let arc_two=original_arc.clone();
            // arc_two.store(false, Ordering::SeqCst);

            // println!("original_arc: {:?}",original_arc);
            // println!("arc_one: {:?}",arc_one);
            // println!("arc_two: {:?}",arc_two);

            // let original_arc=original_arc.load(Ordering::SeqCst);
            // assert!(original_arc);
            // let arc_one=arc_one.load(Ordering::SeqCst);
            // assert!(arc_one);
        }
    }
}
