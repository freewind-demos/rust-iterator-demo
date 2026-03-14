# Rust Iterator Demo

## 简介

演示 Rust 迭代器的用法。

## 基本原理

迭代器是惰性的，不调用 next 不执行。迭代器是 Rust 函数式编程的核心。

## 启动和使用

```bash
cargo run
```

## 教程

### 创建迭代器

```rust
let v = vec![1, 2, 3];
let mut iter = v.iter();
```

### 消费迭代器

```rust
// for 循环
for val in v.iter() { }

// collect
let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
```

### 适配器（不消费）

```rust
let v2: Vec<i32> = v.iter().map(|x| x + 1).collect();
let v3: Vec<i32> = v.iter().filter(|x| *x % 2 == 0).collect();
```
