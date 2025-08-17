mod calc;
fn main() {
    println!("欢迎使用 Rust 高性能计算器");
    println!("请输入表达式，按回车键计算。支持 +, -, *, /, ^, () 符号。");
    println!("输入 'exit' 或 'quit' 退出程序。");
    loop {
        let mut input = String::new();
        println!("请输入表达式：");
        std::io::stdin()
            .read_line(&mut input)
            .expect("读取输入失败");
        let input = input.trim();
        if input.eq_ignore_ascii_case("exit") || input.eq_ignore_ascii_case("quit") {
            println!("退出程序。");
            break;
        } else if input.is_empty() {
            continue;
        }
        match calc::calculate(input) {
            Ok(result) => println!("结果: {result}"),
            Err(e) => println!("错误: {e}"),
        }
    }
}
