# Học Rust qua `main.rs` — dành cho người biết JavaScript/TypeScript

Guide này đọc tuần tự: khái niệm xuất hiện trước, sau đó mới áp dụng vào `main.rs`. Phần Bevy chỉ giải thích đủ để hiểu code hiện tại. Dự án dùng Rust edition 2024 và Bevy 0.20.1. Code game đã có `HelloPlugin`, timer và `DefaultPlugins`; nếu sau này ông đổi `main.rs`, hãy đối chiếu lại phần cuối guide.

## 0. Cách học và chạy ví dụ

Mỗi khối được đánh dấu `rust` bên dưới là **một chương trình hoàn chỉnh, độc lập**. Ông có thể copy nguyên một khối, ghi đè nội dung `src/learn.rs`, rồi chạy lệnh dưới đây từ thư mục root của dự án:

```sh
rustc --edition 2024 src/learn.rs -o /tmp/demo-game-learn
/tmp/demo-game-learn
```

`rustc` là Rust compiler: nó dịch source code thành executable (chương trình chạy được). `--edition 2024` chọn cùng Rust edition với `Cargo.toml`; `-o` chọn đường dẫn file kết quả. Dòng thứ hai chạy file vừa tạo. Lưu ý: nếu lệnh biên dịch báo lỗi, đừng chạy file cũ ở dòng thứ hai; hãy sửa lỗi và biên dịch lại.

Trong repo đã có sẵn [`src/learn.rs`](../src/learn.rs) chứa các ví dụ tổng hợp: chạy ngay bằng hai lệnh trên. Đó là một file học độc lập, không cần Bevy. `rustc` ở đây không tự tải hoặc liên kết dependency Cargo; vì vậy các ví dụ dùng Rust standard library. Chạy game Bevy thật từ root bằng `cargo run`: Cargo đọc `Cargo.toml`, build dependency rồi chạy binary của dự án. `src/learn.rs` không tự trở thành binary của Cargo chỉ vì nằm cạnh `main.rs`.

> Trước khi ghi đè `learn.rs`, ông có thể lưu bản đang học ra file khác. Trong các ví dụ, dòng gây lỗi cố ý được để trong comment: chương trình copy nguyên khối vẫn chạy. Bỏ comment chỉ khi muốn thử lỗi, rồi comment lại trước khi chạy tiếp.

## 1. Chương trình Rust đầu tiên: function, macro và dấu câu

```rust
fn main() {
    println!("Hello, {}!", "ông");
}
```

- `fn` là keyword khai báo **function** (hàm). `main` là **entry point** (điểm bắt đầu) của executable.
- `()` sau tên là danh sách tham số; ở đây trống. `{ ... }` bao quanh thân hàm, tức các lệnh thuộc hàm.
- `println!` là **macro**: một cơ chế nhận cú pháp và mở rộng thành code khi biên dịch. Dấu `!` trong lời gọi cho biết đây là macro; nó không phải dấu phủ định ở vị trí này. Một function bình thường được gọi bằng `name(...)`, không có `!`.
- Chuỗi đầu tiên là **format string**; `{}` là placeholder (chỗ giữ chỗ), được thay bằng đối số tiếp theo. `println!` in ra standard output và thêm xuống dòng; gần với `console.log` về mục đích.
- Dấu `,` ngăn cách các đối số. Dấu `;` kết thúc statement ở đây. `//` bắt đầu comment một dòng; compiler bỏ qua comment.

Macro không chỉ là function viết khác dấu: nó có thể chấp nhận cú pháp khác function thông thường. Chưa cần tự viết macro để hiểu file game.

## 2. `let`, binding, type và scope

```rust
fn main() {
    let score: i32 = 10;
    let player = "Elaina";
    println!("{player}: {score}");

    {
        let bonus = 2;
        println!("bonus = {bonus}");
    }
    // println!("{bonus}"); // Lỗi: bonus đã ra khỏi scope.
}
```

`let` tạo **binding**: liên kết một tên với một giá trị. Hãy coi binding như tên để truy cập giá trị, gần với biến trong JS. `score: i32` ghi rõ **type** (kiểu) của giá trị: `i32` là số nguyên có dấu 32 bit. `=` gán giá trị ban đầu; nó khác `==`, phép so sánh. `player` không ghi type vì compiler suy luận được (**type inference**); suy luận không có nghĩa Rust bỏ kiểm tra kiểu.

**Scope** là vùng code nơi một tên có thể được dùng; cặp `{}` bên trong tạo scope riêng. Ở trên, `bonus` không còn trong scope sau dấu `}`. `println!("{player}")` là cách chèn trực tiếp tên biến vào format string, tương đương dùng `println!("{}", player)` trong trường hợp này.

## 3. `mut`: cho phép binding thay đổi

```rust
fn main() {
    let mut score = 10;
    score = 20;
    println!("score = {score}");

    let fixed = 5;
    // fixed = 6; // Lỗi: binding fixed không mutable.
    println!("fixed = {fixed}");
}
```

Binding mặc định **immutable**: không thể gán lại. `mut` viết tắt của **mutable**, cho phép thay đổi binding hoặc dữ liệu trực tiếp thuộc binding khi các quy tắc khác cho phép. So sánh sơ bộ: `let mut` gần với JS `let`, còn binding không `mut` gần với JS `const`; đây không phải tương đương hoàn toàn vì Rust còn có ownership và reference.

## 4. Function, input, return, expression và unit

```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn show_score(score: i32) {
    println!("score = {score}");
}

fn main() {
    let total = add(2, 3);
    show_score(total);
}
```

`a` và `b` là **parameter** (tham số); `2` và `3` là **argument** (đối số) tại điểm gọi. `-> i32` khai báo kiểu trả về. `a + b` là **expression** (biểu thức) có kết quả; vì không có `;` và nằm cuối block, nó là giá trị trả về. Có thể viết `return a + b;` nếu muốn trả tường minh.

`show_score` không ghi `-> ...`, nên trả về `()` — **unit type**, có một giá trị cũng viết là `()`. Nó thường dùng khi hàm chỉ làm việc gì đó mà không trả dữ liệu hữu ích; tương tự mục đích của `void` trong TS, nhưng unit là một giá trị cụ thể. Thêm `;` vào `a + b;` sẽ bỏ kết quả của expression đó, khiến `add` không còn trả `i32` đúng như khai báo.

## 5. `String`, `str`, `&str` và UTF-8

```rust
fn main() {
    let literal: &'static str = "Cò";
    let mut owned: String = literal.to_string();
    owned.push_str(" học Rust");
    let view: &str = &owned;
    println!("literal = {literal}, số byte = {}", literal.len());
    println!("owned qua view = {view}");
}
```

Một **string literal** (chuỗi viết trực tiếp trong dấu `"`) như `"Cò"` có kiểu `&'static str`. `str` là dữ liệu chuỗi UTF-8 có độ dài không cố định; nó thường được dùng qua reference `&str`. `&str` là một **string slice**: góc nhìn mượn vào chuỗi, bao gồm thông tin vị trí bắt đầu và độ dài theo byte. Nó không sở hữu dữ liệu.

`String` là kiểu chuỗi **sở hữu** dữ liệu, có thể phát triển hoặc sửa khi được phép; dữ liệu của nó được quản lý trên heap. `.to_string()` tạo `String` mới từ literal; `.push_str(...)` nối thêm nội dung. `.len()` đếm **byte**, không phải số ký tự: `Cò` gồm hai ký tự nhưng ba byte UTF-8. JS thường che giấu khác biệt giữa các dạng lưu trữ chuỗi này; Rust thể hiện nó trong type.

Ký hiệu `owned.push_str(...)` là gọi **method** trên giá trị `owned`. `&owned` mượn dữ liệu và, theo ngữ cảnh `&str`, Rust cho phép chuyển reference tới `String` thành string slice. `view` không sao chép toàn bộ chữ.

## 6. Ownership, move, copy và clone

```rust
fn main() {
    let original = String::from("Elaina");
    let moved = original;
    // println!("{original}"); // Lỗi: quyền sở hữu đã chuyển.
    let cloned = moved.clone();
    println!("moved = {moved}, cloned = {cloned}");

    let first = 42;
    let second = first;
    println!("first = {first}, second = {second}");
}
```

**Ownership** (quyền sở hữu) cho Rust biết giá trị nào chịu trách nhiệm quản lý tài nguyên. `String::from(...)` tạo một `String`. Khi `let moved = original`, quyền sở hữu `String` **move** sang `moved`; không thể tiếp tục dùng `original` như trước. Khi owner còn hiệu lực cuối cùng ra khỏi scope, Rust giải phóng tài nguyên của nó; không cần garbage collector để theo dõi String này.

`.clone()` chủ động tạo bản sao độc lập của `String`. Số nguyên như `i32` có trait `Copy`, nên `let second = first` sao chép giá trị và `first` vẫn dùng được. JS gán object thường sao chép reference; đừng mặc định Rust hoạt động giống vậy. `::` trong `String::from` truy cập function gắn với kiểu, được giải thích thêm ở mục 12.

## 7. Borrowing, `&`, `&mut` và lifetime

```rust
fn main() {
    let mut owner = String::from("Elaina");
    let reader: &str = &owner;
    println!("đọc: {reader}");

    let writer: &mut String = &mut owner;
    writer.push_str(" Hume");
    println!("đã sửa: {owner}");
}
```

**Borrowing** là mượn quyền truy cập thay vì chuyển ownership. `&T` là **shared reference** tới `T`: thường dùng để đọc; `&mut T` là **mutable reference**: cho phép truy cập độc quyền để sửa. Trong ví dụ, `reader` mượn đọc rồi được dùng lần cuối tại `println!`; sau đó `writer` mượn sửa. Compiler theo dõi chỗ reference thực sự được dùng.

**Lifetime** là khoảng thời gian reference có thể được dùng an toàn; nó ràng buộc dữ liệu được tham chiếu phải còn hợp lệ. `'static` là lifetime có thể kéo dài suốt thời gian chương trình chạy, như dữ liệu của string literal. Nó không có nghĩa biến cục bộ giữ reference phải tồn tại mãi, và ghi `'static` không làm dữ liệu ngắn hạn tự sống lâu hơn. Không phải mọi `&str` đều là `&'static str`: `reader` mượn từ `owner`.

Với dữ liệu thông thường, compiler không cho một mutable borrow đang được dùng đồng thời với một borrow xung đột của cùng dữ liệu. Đây là mô hình nền; một số kiểu đặc biệt có interior mutability, không có trong ví dụ này.

### `mut` khác `&mut` ở đâu?

```rust
fn main() {
    let mut text = String::from("Elaina");
    let reference: &mut String = &mut text;
    reference.push_str(" Hume");
    println!("{text}");
}
```

- `let mut text`: binding `text` cho phép thay đổi giá trị của chính nó và cho phép mượn mutable khi hợp lệ.
- `&mut text`: tạo mutable reference mượn `text`.
- `reference: &mut String`: kiểu của reference cho biết quyền sửa dữ liệu được mượn. Bản thân binding `reference` không cần `mut` chỉ để sửa `String` qua reference này; nó chỉ cần `mut` nếu muốn gán lại binding đó.

Trong Bevy, `for mut name in &mut query` có thêm `mut name` vì item Bevy trả về là một wrapper có cơ chế truy cập mutable; không thể suy ra mọi `&mut T` đều cần binding `mut`.

## 8. Tuple: nhóm giá trị theo vị trí

```rust
fn main() {
    let pair: (&str, i32) = ("Elaina", 3);
    println!("{} có {} điểm", pair.0, pair.1);
    let (name, score) = pair;
    println!("{name}: {score}");
    let single = (42,);
    println!("{}", single.0);
}
```

**Tuple** nhóm số lượng phần tử cố định, mỗi vị trí có type riêng. `(&str, i32)` là type; `("Elaina", 3)` là giá trị. `.0`, `.1` đọc field theo vị trí bắt đầu từ 0. `let (name, score) = pair` là **destructuring**: tách tuple vào các binding. `(42,)` là tuple một phần tử; `(42)` chỉ là số `42` trong ngoặc.

Trong `commands.spawn((Person, Name(...)))`, cặp ngoặc ngoài là đối số của method; cặp ngoặc trong tạo tuple các component. Một tuple không phải array JS có thể tùy ý thay đổi độ dài.

## 9. Struct, tuple struct và unit-like struct

```rust
#[derive(Debug)]
struct Person;

#[derive(Debug)]
struct Name(String);

fn main() {
    let person = Person;
    let name = Name(String::from("Elaina"));
    println!("person = {person:?}, tên = {}", name.0);
}
```

`struct` định nghĩa một type mới. `Person` là **unit-like struct**: không có field; `Person` cũng là cách tạo giá trị của type này. `Name(String)` là **tuple struct**: type mới có field theo vị trí, ở đây field `.0` là `String`. `Name(...)` tạo giá trị `Name`. `Name` và `String` là hai type riêng, không tự thay thế nhau chỉ vì một type chứa type kia.

`{:?}` dùng định dạng debug. `#[derive(Debug)]` giúp compiler tạo implementation cần thiết để in debug; phần tiếp theo giải thích attribute và trait. Trong game, `Person` là dấu hiệu gắn vào entity, còn `Name` chứa tên.

## 10. Trait, `impl`, `self`, `pub` và derive

```rust
trait Describe {
    fn describe(&self) -> String;
}

#[derive(Debug)]
pub struct Name(String);

impl Describe for Name {
    fn describe(&self) -> String {
        format!("Tên: {}", self.0)
    }
}

fn main() {
    let name = Name(String::from("Elaina"));
    println!("{}; {:?}", name.describe(), name);
}
```

**Trait** mô tả khả năng/hợp đồng của type. `Describe` yêu cầu method `describe`; có nét giống interface TS nhưng còn tham gia vào cách Rust chọn implementation và ràng buộc generic. `impl Describe for Name` cung cấp **implementation** (phần triển khai) trait đó cho `Name`.

`&self` là tham số đặc biệt: method mượn instance đang gọi để đọc; khi gọi `name.describe()`, Rust cung cấp `self` tương ứng. `self.0` đọc field thứ nhất. `format!` là macro tạo `String`, tương tự cách format của `println!` nhưng trả chuỗi thay vì in.

`#[...]` là **attribute**, gắn chỉ dẫn vào phần tử theo sau. `#[derive(Debug)]` gọi một **derive macro** để sinh implementation của trait `Debug`. Trong game, `#[derive(Component)]` và `#[derive(Resource)]` dùng derive macro do Bevy cung cấp, giúp type trở thành component/resource tương ứng. Không phải cứ viết tên trait bất kỳ vào derive là compiler tự biết cách sinh implementation.

`pub` nghĩa là **public**: cho phép truy cập từ các module khác theo quy tắc visibility của Rust. Nó không tự đăng ký `HelloPlugin` với Bevy.

## 11. Generic: type parameter và generic argument

```rust
#[derive(Debug)]
struct Boxed<T>(T);

fn main() {
    let number: Boxed<i32> = Boxed(42);
    let name: Boxed<String> = Boxed(String::from("Elaina"));
    println!("{:?}; {:?}", number, name);
}
```

**Generic** cho phép định nghĩa cấu trúc dùng được với nhiều type. Trong `struct Boxed<T>`, `T` là **type parameter**: chỗ đại diện cho type. Trong `Boxed<i32>`, `i32` là **generic argument** (đối số kiểu) cụ thể; trong `Boxed<String>`, argument là `String`. Dấu `<...>` bao type argument tại vị trí này, không phải phép so sánh. Rust có thể suy luận type argument trong `Boxed(42)` từ type khai báo bên trái.

Trong `Query<&Name, With<Person>>`, generic arguments của `Query` là `&Name` và `With<Person>`; `Person` lại là argument của `With`. Hai dấu `>>` đóng hai nhóm `<...>` lồng nhau. TypeScript cũng có generic, ví dụ `Boxed<string>`; cơ chế runtime và type system không hoàn toàn giống nhau.

## 12. Module, `use`, đường dẫn `::` và wildcard `*`

```rust
mod greetings {
    pub fn hello() {
        println!("Xin chào!");
    }
}

use greetings::hello;

fn main() {
    hello();
    greetings::hello();
    {
        use greetings::*;
        hello();
    }
}
```

**Module** nhóm code và tạo namespace (không gian tên). `mod greetings` khai báo module; `pub` cho phép code bên ngoài module truy cập function. `greetings::hello` là **path** (đường dẫn) tới function; `::` ngăn cách các phần. `use greetings::hello` đưa tên `hello` vào scope, gần giống một cách import tên.

`use some_module::{A, B};` gom hai đường dẫn chung tiền tố. `use some_module::*;` là **wildcard import**: đưa các tên public có thể truy cập trong module đó vào scope; dấu `*` ở vị trí này không phải nhân. `prelude` là tên thường dùng cho module gom những tên hay dùng.

`Type::function(...)` cũng dùng `::` để gọi **associated function** gắn với type, chẳng hạn `String::from(...)`; khác với `value.method(...)`, nó không cần một instance ở bên trái dấu `::`. `App::new()` và `Timer::from_seconds(...)` trong game là ví dụ cùng dạng.

## 13. Method, `impl`, `&self`, `&mut self` và `Self`

```rust
struct Name(String);

impl Name {
    fn new(value: &str) -> Self {
        Self(value.to_string())
    }

    fn rename(&mut self, value: &str) {
        self.0 = value.to_string();
    }

    fn show(&self) {
        println!("{}", self.0);
    }
}

fn main() {
    let mut name = Name::new("Elaina");
    name.rename("Renzo");
    name.show();
}
```

`impl Name` đặt các associated item trực tiếp trên type. `new` không có `self`, nên gọi bằng `Name::new(...)`. `Self` viết hoa là type đang được triển khai, ở đây là `Name`; `Self(...)` tạo tuple struct đó. `show(&self)` mượn instance để đọc; `rename(&mut self, ...)` mượn instance để sửa, nên `name` phải mutable. `self` viết thường là instance đang được thao tác.

Trong `impl Plugin for HelloPlugin` của game, `fn build(&self, app: &mut App)` triển khai method do trait `Plugin` yêu cầu: mượn plugin để đọc và mượn `App` để cấu hình.

### Enum và variant

```rust
#[derive(Debug)]
enum TimerMode {
    Once,
    Repeating,
}

fn main() {
    let modes = (TimerMode::Once, TimerMode::Repeating);
    println!("{:?}, {:?}", modes.0, modes.1);
}
```

`enum` định nghĩa một type có các lựa chọn gọi là **variant**. `TimerMode::Repeating` dùng đường dẫn `::` để chọn variant `Repeating`. Ví dụ này tự định nghĩa enum để học cú pháp; timer thật trong game dùng enum của Bevy.

### Method chaining

```rust
fn main() {
    let text = "  Rust  ".trim().to_uppercase();
    println!("{text}");
}
```

**Method chaining** là nối các lời gọi: `trim()` trả chuỗi đã bỏ khoảng trắng ở hai đầu, rồi `to_uppercase()` tạo chữ hoa từ kết quả đó. Trong game, timer được `tick(...)` rồi gọi `just_finished()` trên kết quả; thứ tự và type trả về tùy chữ ký method, không phải mọi method đều có thể nối tùy ý.

## 14. Function như giá trị; không nhầm truyền với gọi

```rust
fn hello() {
    println!("Xin chào!");
}

fn run_twice(action: fn()) {
    action();
    action();
}

fn main() {
    run_twice(hello);
}
```

`hello` là function được truyền vào; `hello()` là gọi nó. `fn()` trong type của `action` biểu diễn function pointer không có đối số và trả unit. Bevy nhận `add_people` trong `.add_systems(Startup, add_people)` rồi tự gọi system khi schedule chạy. Cơ chế Bevy hỗ trợ nhiều chữ ký system hơn ví dụ function pointer đơn giản này.

## 15. `if`, `bool`, `for`, `in`, `break` và `*`

```rust
fn main() {
    let names = ["Elaina", "Renzo", "Zayna"];
    for name in &names {
        if *name == "Renzo" {
            println!("Tìm thấy {name}");
            break;
        }
    }
}
```

`[...]` tạo một **array** có độ dài cố định; ở đây chứa ba string literal. `for name in &names` duyệt các phần tử bằng cách mượn array. `name` trong ví dụ này là reference tới một phần tử, nên `*name` **dereference**: truy cập giá trị mà reference trỏ tới. `*` ở đây khác wildcard import; ngữ cảnh quyết định nghĩa.

`==` so sánh bằng và cho kết quả kiểu `bool` (`true` hoặc `false`). `if` yêu cầu `bool`, không dùng truthy/falsy tổng quát như JS. `break` thoát vòng lặp ngay. Với `name.0` trong game, Rust tự dereference phù hợp khi truy cập field, nên không cần viết `(*name).0`.

## 16. Từ Rust sang Bevy: những từ cần biết

- **App**: đối tượng quản lý ứng dụng Bevy, gồm world, schedule và plugin.
- **World**: nơi Bevy quản lý entity, component và resource.
- **Entity**: một định danh cho đối tượng trong world; entity có thể được gắn nhiều component.
- **Component**: dữ liệu hoặc dấu hiệu gắn với từng entity, như `Name` hay `Person`.
- **Resource**: dữ liệu dùng chung trong world, truy cập theo type; `GreetTimer` giữ timer chung.
- **System**: function được Bevy đăng ký để chạy; Bevy cung cấp các tham số system tương ứng.
- **Schedule**: nhóm system chạy ở giai đoạn nhất định. `Startup` để khởi tạo, `Update` chạy theo các lần update.
- **Plugin**: đơn vị cấu hình app; `HelloPlugin` đăng ký resource và system. `DefaultPlugins` thêm một tập plugin mặc định, bao gồm hạ tầng chạy app/cửa sổ theo cấu hình Bevy.

Đây là giải thích đủ dùng để đọc chương trình, không phải đầy đủ kiến trúc Bevy.

## 17. Đọc `main.rs` hiện tại từ trên xuống

Mở [`main.rs`](../src/main.rs) cạnh guide. Những đoạn được nhắc dưới đây là **trích dẫn để đọc**, còn các ví dụ copy/chạy độc lập nằm ở các mục trước.

### `use bevy::{ ... };`

Đây là một nhóm import lồng nhau. `DefaultPlugins` là tập plugin mặc định; `app::prelude::*` đưa các tên thường dùng từ app prelude vào scope, gồm `App`, `Plugin`, `Startup`, `Update`. Các tên còn lại được import rõ đường dẫn: `Component`, `With`, `Resource`, `IntoScheduleConfigs`, `Commands`, `Query`, `Res`, `ResMut`, `Time`, `Timer`, `TimerMode`. `IntoScheduleConfigs` là trait cho phép gọi `.chain()` trên cấu hình system tương ứng.

### `GreetTimer`, `Person` và `Name`

`#[derive(Resource)] struct GreetTimer(Timer);` tạo tuple struct chứa một `Timer` và cho phép Bevy dùng nó làm resource. `#[derive(Component)] struct Person;` tạo component đánh dấu một người. `#[derive(Component)] struct Name(String);` tạo component chứa tên. `.0` trên `GreetTimer` hoặc `Name` truy cập field đầu tiên của tuple struct tương ứng; phải nhìn type để biết field đó là `Timer` hay `String`.

### `add_people(mut commands: Commands)`

Đây là system nhận `Commands` từ Bevy. `mut commands` cho phép gọi các thao tác cần mutable access. Mỗi `commands.spawn((Person, Name("...".to_string())))` tạo một entity với tuple hai component. Commands xếp thay đổi world để Bevy áp dụng sau; các entity tạo trong `Startup` có mặt khi `Update` chạy. Ba tên ban đầu là Elaina Proctor, Renzo Hume và Zayna Nieves.

### `greet_people(time: Res<Time>, mut timer: ResMut<GreetTimer>, query: Query<&Name, With<Person>>)`

- `Res<Time>` cho system đọc resource thời gian; `time.delta()` trả thời gian đã trôi qua từ update trước theo đồng hồ Bevy.
- `ResMut<GreetTimer>` cho phép sửa resource `GreetTimer`; `mut timer` cho phép thao tác mutable trên wrapper mà Bevy cung cấp.
- `Query<&Name, With<Person>>` yêu cầu đọc `Name` của entity đồng thời có `Person`. Entity thiếu một trong hai không khớp; filter `With<Person>` không trả về `Person` trong biến `name`.
- `timer.0.tick(time.delta()).just_finished()` là **method chaining** trong code hiện tại: lấy `Timer`, cập nhật bằng delta, rồi hỏi timer có vừa hoàn thành trong lần tick này không. Chỉ khi điều kiện đúng mới duyệt query và `println!("hello {}!", name.0)`.
- `for name in &query` duyệt các kết quả đọc; không nên dựa vào thứ tự entity trong query.

### `update_people(mut query: Query<&mut Name, With<Person>>)`

`&mut Name` yêu cầu quyền sửa component `Name`. `mut query` cho phép mượn query bằng `&mut query`; `for mut name` cho phép sửa qua wrapper Bevy cung cấp. `if name.0 == "Elaina Proctor"` so sánh nội dung `String` với literal. Khi khớp, field được gán `String` mới là `"Elaina Hume"`; `break` dừng sau kết quả khớp đầu tiên. Nếu có nhiều tên cũ, không dựa vào thứ tự query để đoán entity nào được đổi.

### `pub struct HelloPlugin;` và `impl Plugin for HelloPlugin`

`HelloPlugin` là unit-like struct public. `impl Plugin for HelloPlugin` triển khai trait `Plugin` của Bevy. Trong `build(&self, app: &mut App)`, `app.insert_resource(...)` tạo `GreetTimer` chứa `Timer::from_seconds(2.0, TimerMode::Repeating)`: timer hai giây, lặp lại. `TimerMode::Repeating` là một variant của enum `TimerMode`; có thể hiểu enum Rust là type có các lựa chọn được định nghĩa sẵn.

`app.add_systems(Startup, add_people)` đăng ký hàm khởi tạo. `app.add_systems(Update, (update_people, greet_people).chain())` đăng ký hai system trong `Update`; `.chain()` đặt `update_people` trước `greet_people`. Sau khi tên được đổi, các lần update tiếp theo vẫn tìm tên cũ nhưng không tìm thấy trong ba người ban đầu.

### `main`

`App::new()` tạo app; `.add_plugins(DefaultPlugins)` thêm plugin mặc định; `.add_plugins(HelloPlugin)` thêm plugin của chương trình; `.run()` chuyển điều khiển cho runner. Với cấu hình hiện tại, app dùng runner cửa sổ từ `DefaultPlugins` và chạy vòng update cho tới khi thoát. System chào chỉ in khi timer báo vừa hoàn thành, khoảng mỗi hai giây theo thời gian Bevy; thứ tự các tên trong output không được đảm bảo. Có thể đóng cửa sổ để kết thúc. Môi trường không có giao diện đồ họa có thể không chạy được cửa sổ.

## 18. Thử thay đổi và tự kiểm tra

1. Chạy `src/learn.rs` như mục 0, sau đó thử copy từng ví dụ để tập trung vào một khái niệm.
2. Ở mục 7, thử dùng lại `reader` sau lời gọi `writer.push_str(...)`; quan sát lỗi borrowing, rồi xóa dòng thử để chương trình chạy lại.
3. Ở mục 8, thử thay `(42,)` thành `(42)` rồi xem vì sao không còn truy cập được `.0`.
4. Chạy game bằng `cargo run`, quan sát tên đã đổi và lời chào lặp lại. Đọc lại mục 17 để nối output với system và timer.
