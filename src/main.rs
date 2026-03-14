fn main() {
    println!("=== Rust 迭代器演示 ===\n");

    // 1. 创建迭代器
    let v = vec![1, 2, 3, 4, 5];
    let mut iter = v.iter();

    // next 方法消费迭代器
    println!("第一个元素: {:?}", iter.next());
    println!("第二个元素: {:?}", iter.next());
    println!("第三个元素: {:?}", iter.next());

    // 2. for 循环遍历
    println!("\n遍历所有元素:");
    for val in v.iter() {
        print!("{} ", val);
    }
    println!();

    // 3. 迭代器适配器（返回新迭代器，不消费）
    let v2: Vec<i32> = v.iter().map(|x| x + 1).collect();
    println!("\nmap 后: {:?}", v2);

    let v3: Vec<i32> = v.iter().filter(|x| *x % 2 == 0).collect();
    println!("filter 偶数: {:?}", v3);

    // 4. 链式调用
    let result: i32 = v.iter()
        .map(|x| x * 2)
        .filter(|x| *x > 5)
        .sum();
    println!("链式调用结果: {}", result);

    // 5. 其他方法
    let v4 = vec![1, 2, 3, 4, 5];
    println!("\nsum: {}", v4.iter().sum::<i32>());
    println!("product: {}", v4.iter().product::<i32>());
    println!("count: {}", v4.iter().count());
    println!("find: {:?}", v4.iter().find(|&&x| x == 3));
    println!("any: {}", v4.iter().any(|&x| x > 3));
    println!("all: {}", v4.iter().all(|&x| x > 0));

    // 6. enumerate
    println!("\nenumerate:");
    for (index, value) in v4.iter().enumerate() {
        print!("{}:{} ", index, value);
    }
    println!();

    // 7. zip
    let a = [1, 2, 3];
    let b = [4, 5, 6];
    println!("\nzip:");
    for (x, y) in a.iter().zip(b.iter()) {
        print!("({}, {}) ", x, y);
    }
    println!();

    // 8. 迭代所有权
    let v5 = vec![String::from("hello"), String::from("world")];
    let total: usize = v5.iter().map(|s| s.len()).sum();
    println!("\n字符串总长度: {}", total);

    // into_iter 获取所有权
    let v6 = vec![1, 2, 3];
    let sum: i32 = v6.into_iter().sum();
    println!("into_iter sum: {}", sum);

    println!("\n=== 总结 ===");
    println!("迭代器是惰性的，不调用 next 不执行");
    println!("迭代器适配器转换迭代器，不消费");
    println!("消费适配器产生最终结果");
    println!("迭代器是 Rust 函数式编程的核心");
}
