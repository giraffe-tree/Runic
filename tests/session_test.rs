// ============================================================================
// Rust 集成测试（Integration Test）
// ============================================================================
//
// 文件位置：tests/session_test.rs
// Rust 约定：tests/ 目录下的文件是集成测试，每个文件会被编译成独立的二进制
//
// 运行方式：
//   cargo test           # 运行所有测试
//   cargo test session   # 只运行名字包含 "session" 的测试
//   cargo test -- --nocapture  # 显示 println! 输出
//
// 与单元测试的区别：
//   - 单元测试：写在 src/ 文件里，可以访问私有成员
//   - 集成测试：写在 tests/ 目录，只能访问 public API（像外部用户一样）
// ============================================================================

// 引入被测 crate
// extern crate 声明引入 lib.rs 定义的库
extern crate runic;

// 从 runic crate 引入需要测试的类型
// 注意：这要求这些类型是 pub（public）的
use runic::Session;
use runic::types::{Message, Role, ToolResult};

// ============================================================================
// 第 1 个测试：最基本的 Session 创建
// ============================================================================

// #[test] 是一个属性宏（attribute macro）
// 它告诉 Rust："这是一个测试函数"
// cargo test 会自动发现并执行所有带 #[test] 的函数
#[test]

// fn 定义函数
// 函数名：test_new_without_system_prompt
// Rust 函数命名规范：snake_case（小写+下划线）
// 测试函数通常以 test_ 开头，这样容易筛选
fn test_new_without_system_prompt() {
    // ------ 变量声明 ------
    // let 声明变量，Rust 是静态类型语言，但这里用了类型推断
    // Session::new() 返回 Session，编译器自动知道 session 的类型
    // 也可以显式写：let session: Session = Session::new(None);
    let session = Session::new(None);

    // ------ 断言宏（Assertion Macros）------
    // assert_eq! 是宏（macro），以 ! 结尾的都是宏
    // 宏在编译期展开成代码，不是函数调用
    // 第一个参数：实际值，第二个参数：期望值
    // 如果不相等，测试失败，打印详细错误
    assert_eq!(session.get_messages().len(), 0);

    // 其他常用断言：
    // assert!(condition)        - 断言条件为 true
    // assert_ne!(a, b)          - 断言 a != b
    // assert!(result.is_ok())   - 断言 Result 是 Ok
}

// ============================================================================
// 第 2 个测试：Option 类型和 Some()
// ============================================================================

#[test]
fn test_new_with_system_prompt() {
    // ------ String 类型 ------
    // String::from("...") 创建可增长的堆分配字符串
    // 与 "..."（&str，字符串切片）不同，String 拥有数据所有权
    let system_prompt = String::from("You are a helpful assistant");

    // ------ Option<T> 枚举 ------
    // Option 是 Rust 标准库的核心类型，表示"可能有值"
    // enum Option<T> {
    //     Some(T),  // 有值
    //     None,     // 无值
    // }
    // 这里用 Some() 包装 system_prompt，表示"有系统提示词"
    let session = Session::new(Some(system_prompt));

    // ------ 方法链调用 ------
    // session.get_messages() 返回 &[Message]（切片引用）
    // .len() 获取切片长度
    assert_eq!(session.get_messages().len(), 1);

    // ------ 索引访问 ------
    // [0] 取下标，返回 &Message（对 Message 的引用）
    // .role 访问 Message 的 role 字段
    // Role::System 是枚举变体
    assert_eq!(session.get_messages()[0].role, Role::System);

    // 验证内容
    // .content 访问字段，返回 &String
    // 与 "..." 比较时，Rust 自动解引用比较
    assert_eq!(session.get_messages()[0].content, "You are a helpful assistant");
}

// ============================================================================
// 第 3 个测试：impl Into<String>（泛型参数）
// ============================================================================

#[test]
fn test_add_user_message() {
    // ------ mut 关键字 ------
    // Rust 变量默认不可变（immutable）
    // mut 表示"可变的"，只有声明 mut 才能修改
    let mut session = Session::new(None);

    // ------ Into Trait ------
    // add_user_message 的签名：fn add_user_message(&mut self, content: impl Into<String>)
    // impl Into<String> 是 trait bound 的简写，意思是：
    // "任何可以转换为 String 的类型"
    //
    // "Hello" 是 &str（字符串切片），它可以 Into<String>
    // Rust 自动调用 .into() 转换
    session.add_user_message("Hello, world!");

    assert_eq!(session.get_messages().len(), 1);
    assert_eq!(session.get_messages()[0].role, Role::User);
    assert_eq!(session.get_messages()[0].content, "Hello, world!");

    // 也可以传 String
    session.add_user_message(String::from("Second message"));
    assert_eq!(session.get_messages().len(), 2);
}

// ============================================================================
// 第 4 个测试：Default Trait
// ============================================================================

#[test]
fn test_default() {
    // ------ Default Trait ------
    // Session 实现了 Default trait，提供默认值
    // Session::default() 等价于 Session::new(None)
    let session = Session::default();

    assert_eq!(session.get_messages().len(), 0);

    // 也可以用泛型函数：
    // let session: Session = Default::default();
}

// ============================================================================
// 第 5 个测试：多轮对话流程
// ============================================================================

#[test]
fn test_conversation_flow() {
    let mut session = Session::new(Some("System prompt".to_string()));

    // 模拟一轮对话
    session.add_user_message("你好");
    session.add_assistant_message("你好！有什么可以帮你的？");
    session.add_user_message("帮我写个 Rust 函数");

    // ------ 变量绑定复用 ------
    // 用 let 把结果存到变量，避免重复调用
    let messages = session.get_messages();

    // 验证数量：1 system + 3 conversation = 4
    assert_eq!(messages.len(), 4);

    // 验证顺序
    // 用数组索引访问每个消息
    assert_eq!(messages[0].role, Role::System);
    assert_eq!(messages[1].role, Role::User);
    assert_eq!(messages[2].role, Role::Assistant);
    assert_eq!(messages[3].role, Role::User);

    // 验证内容
    assert_eq!(messages[1].content, "你好");
    assert_eq!(messages[2].content, "你好！有什么可以帮你的？");
}

// ============================================================================
// 第 6 个测试：clear 功能
// ============================================================================

#[test]
fn test_clear_keeps_system_message() {
    let mut session = Session::new(Some("System prompt".to_string()));
    session.add_user_message("用户消息");
    session.add_assistant_message("助手回复");

    assert_eq!(session.get_messages().len(), 3); // 1 system + 2 messages

    // clear 应该只保留 system 消息
    session.clear();

    // 验证只剩 1 条
    assert_eq!(session.get_messages().len(), 1);
    assert_eq!(session.get_messages()[0].role, Role::System);
    assert_eq!(session.get_messages()[0].content, "System prompt");
}

#[test]
fn test_clear_without_system() {
    // 没有 system prompt 时，clear 应该清空所有
    let mut session = Session::new(None);
    session.add_user_message("用户消息");

    session.clear();

    assert_eq!(session.get_messages().len(), 0);
}

// ============================================================================
// 第 7 个测试：ToolResult 和工具消息
// ============================================================================

#[test]
fn test_add_tool_result() {
    let mut session = Session::new(None);

    // ------ 关联函数（Associated Function）------
    // ToolResult::success 是"关联函数"，类似其他语言的静态方法
    // 用 :: 调用，不需要实例
    // 签名：fn success(id: impl Into<String>, output: impl Into<String>) -> ToolResult
    let result = ToolResult::success("call_123", "Command output here");

    // ------ 引用借用（Borrowing）------
    // &result 创建对 result 的引用（借用）
    // session.add_tool_result 借用了 result，但不获取所有权
    // 调用后 result 仍然有效
    session.add_tool_result(&result);

    assert_eq!(session.get_messages().len(), 1);

    let msg = &session.get_messages()[0];
    assert_eq!(msg.role, Role::Tool);
    assert_eq!(msg.content, "Command output here");

    // ------ Option 匹配 ------
    // tool_call_id 是 Option<String>
    // 用 as_ref() 获取 Option<&String> 避免所有权转移
    // unwrap() 取出 Some 中的值，如果是 None 会 panic（测试失败）
    assert_eq!(msg.tool_call_id.as_ref().unwrap(), "call_123");
}

// ============================================================================
// 第 8 个测试：错误处理测试
// ============================================================================

#[test]
fn test_tool_result_error() {
    // 创建错误结果
    let error_result = ToolResult::error("call_456", "Command not found");

    // 验证 is_error 标志
    assert!(error_result.is_error);

    let mut session = Session::new(None);
    session.add_tool_result(&error_result);

    // 错误结果也会作为消息添加
    assert_eq!(session.get_messages().len(), 1);
}

// ============================================================================
// 第 9 个测试：should_panic（测试panic）
// ============================================================================

// 如果你想测试"某些操作会导致 panic"，用这个属性
// #[test]
// #[should_panic(expected = "index out of bounds")]
// fn test_out_of_bounds_panic() {
//     let session = Session::new(None);
//     // 空 session，访问第 0 个元素会 panic
//     let _ = session.get_messages()[0];
// }

// ============================================================================
// 第 10 个测试：更复杂的断言
// ============================================================================

#[test]
fn test_complex_assertions() {
    let mut session = Session::new(Some("System".to_string()));
    session.add_user_message("Test");

    // assert! 后面跟布尔表达式
    assert!(!session.get_messages().is_empty());
    assert!(session.get_messages().len() > 0);

    // assert_ne! 断言不相等
    assert_ne!(session.get_messages().len(), 0);

    // 用 matches! 宏检查枚举（Rust 1.42+）
    // 检查第一条消息的角色是 System
    assert!(matches!(session.get_messages()[0].role, Role::System));

    // 检查第二条是 User
    assert!(matches!(session.get_messages()[1].role, Role::User));
}

// ============================================================================
// 辅助函数：测试中复用的逻辑
// ============================================================================

// 普通函数，不是测试，给测试用
fn create_test_session_with_history(count: usize) -> Session {
    let mut session = Session::new(Some("System".to_string()));
    for i in 0..count {
        session.add_user_message(format!("Message {}", i));
    }
    session
}

#[test]
fn test_with_helper() {
    // 使用辅助函数创建 session
    let session = create_test_session_with_history(5);

    // 1 system + 5 user = 6
    assert_eq!(session.get_messages().len(), 6);
}
