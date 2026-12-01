---
type: codebase
tags:
  - domain/project
  - domain/rust
  - domain/bevy
source_paths:
  - .gitignore
  - Cargo.toml
  - Cargo.lock
  - src/scene.rs
  - src/player.rs
  - src/main.rs
  - .context/Board/01 - Khởi tạo cửa sổ và cảnh thử.md
verified_at: 2026-12-01
---

# 01 - Khởi tạo cửa sổ và cảnh thử

Thẻ gốc: [[Board/01 - Khởi tạo cửa sổ và cảnh thử|01 - Khởi tạo cửa sổ và cảnh thử]].

Mục tiêu: hiểu ứng dụng được cấu hình, khởi động và đưa các phần của game vào cùng một chương trình. Đây là code **hiện tại**; cảnh thử của task 01 đã được các task sau thay thế. Đọc các file theo thứ tự số, đồng thời mở nguồn tương ứng trong trình soạn thảo.

Các số ở đầu dòng trong khung mã là **số dòng để tra cứu**, không phải một phần của chương trình. Những phần lặp được giải thích kỹ ở lần xuất hiện đầu và liên kết từ các task sau. Các ví dụ về hành vi đều dựa trên việc đọc mã, không tự khẳng định đã chạy thử giao diện trong lần viết tài liệu này.

Bốn ý nền: ứng dụng giữ dữ liệu và điều phối cập nhật; một đối tượng trong thế giới có thể gắn nhiều mảnh dữ liệu; dữ liệu dùng chung có thể được nhiều phần đọc; các hàm xử lý được đăng ký vào từng giai đoạn. Xem [[Maps/Bevy foundations|tổng quan App, World, Entity, Component, Resource, System, Schedule, Plugin]]; tài liệu này không tự đánh giá mức độ ông đã nắm.

## Lộ trình đọc

Mở lần lượt từng chương. Các task có chung hàm sẽ dẫn lại phần liên quan; task 21 chưa được triển khai.

- [[Codebase/Review theo task/01 - Khởi tạo cửa sổ và cảnh thử|01 - Khởi tạo cửa sổ và cảnh thử]]
- [[Codebase/Review theo task/02 - Chỉnh góc camera và vùng nhìn|02 - Chỉnh góc camera và vùng nhìn]]
- [[Codebase/Review theo task/03 - Dựng các hàng tĩnh và ánh sáng|03 - Dựng các hàng tĩnh và ánh sáng]]
- [[Codebase/Review theo task/04 - Tạo nhân vật và vị trí trên lưới|04 - Tạo nhân vật và vị trí trên lưới]]
- [[Codebase/Review theo task/05 - Nhảy theo ô và nhận lệnh liên tiếp|05 - Nhảy theo ô và nhận lệnh liên tiếp]]
- [[Codebase/Review theo task/06 - Chặn ô có cây đá và giới hạn phía sau|06 - Chặn ô có cây đá và giới hạn phía sau]]
- [[Codebase/Review theo task/07 - Camera theo dõi tiến độ nhân vật|07 - Camera theo dõi tiến độ nhân vật]]
- [[Codebase/Review theo task/08 - Camera tự tiến và thua khi bị bỏ lại|08 - Camera tự tiến và thua khi bị bỏ lại]]
- [[Codebase/Review theo task/09 - Sinh các hàng cỏ liên tục|09 - Sinh các hàng cỏ liên tục]]
- [[Codebase/Review theo task/10 - Sinh hàng đường xen kẽ cỏ|10 - Sinh hàng đường xen kẽ cỏ]]
- [[Codebase/Review theo task/11 - Cho xe chạy trên các hàng đường|11 - Cho xe chạy trên các hàng đường]]
- [[Codebase/Review theo task/12 - Tính và hiển thị điểm tiến xa|12 - Tính và hiển thị điểm tiến xa]]
- [[Codebase/Review theo task/13 - Va chạm xe và kết thúc lượt chơi|13 - Va chạm xe và kết thúc lượt chơi]]
- [[Codebase/Review theo task/14 - Thêm đường ray và tàu|14 - Thêm đường ray và tàu]]
- [[Codebase/Review theo task/15 - Sinh sông và các khúc gỗ trôi|15 - Sinh sông và các khúc gỗ trôi]]
- [[Codebase/Review theo task/16 - Đứng trên gỗ và rơi xuống nước|16 - Đứng trên gỗ và rơi xuống nước]]
- [[Codebase/Review theo task/17 - Nhặt và hiển thị coin|17 - Nhặt và hiển thị coin]]
- [[Codebase/Review theo task/18 - Menu, màn kết thúc và chơi lại|18 - Menu, màn kết thúc và chơi lại]]
- [[Codebase/Review theo task/19 - Lưu và hiển thị điểm cao nhất|19 - Lưu và hiển thị điểm cao nhất]]
- [[Codebase/Review theo task/20 - Tăng độ khó theo quãng đường|20 - Tăng độ khó theo quãng đường]]
- [[Codebase/Review theo task/21 - Hiển thị kỷ lục trên menu|21 - Hiển thị kỷ lục trên menu]]

## Đọc code theo từng đoạn

### Cargo.toml: dự án và thư viện

Nguồn: `Cargo.toml`, dòng 1–17.

```toml
   1 | [package]
   2 | name = "demo-game"
   3 | version = "0.1.0"
   4 | edition = "2024"
   5 |
   6 | [dependencies]
   7 | bevy = { version = "=0.20.1", features = ["dynamic_linking"] }
   8 | chacha20 = { version = "=0.10.2", features = ["rng"] }
   9 | rand = { version = "=0.10.4", default-features = false, features = ["std"] }
  10 |
  11 | # Enable a small amount of optimization in the dev profile.
  12 | [profile.dev]
  13 | opt-level = 1
  14 |
  15 | # Enable a large amount of optimization in the dev profile for dependencies.
  16 | [profile.dev.package."*"]
  17 | opt-level = 3
```

- Dòng 1–4: `[package]` mở nhóm thông tin gói; tên `demo-game`, phiên bản của chính game `0.1.0`, edition `2024` là bộ quy tắc ngôn ngữ. Edition không phải phiên bản game hay phiên bản thư viện.
- Dòng 6–9: `[dependencies]` khai báo thứ được dùng. Dấu `=` trong chuỗi phiên bản yêu cầu đúng bản đó: Bevy `0.20.1`, `chacha20` `0.10.2`, `rand` `0.10.4`. Các mục `features` bật chức năng tương ứng; `dynamic_linking` thay đổi cách liên kết khi phát triển, không phải logic điểm hay bản đồ. `default-features = false` tắt nhóm mặc định của `rand`, sau đó `std` được bật rõ ràng.
- Dòng 11–17: `#` là comment TOML. Cấu hình dev tối ưu code dự án mức 1, dependency mức 3; trade-off là thời gian biên dịch và hiệu năng khi chạy. `Cargo.lock` chốt cây phiên bản thực tế; xem cùng `Cargo.toml` khi tái lập môi trường.
- Từ root repo chạy `cargo run`; để nguyên thư mục làm việc vì file kỷ lục dùng đường dẫn tương đối. `target/` là sản phẩm build; `highscore.txt`, `highscore.tmp` và `tmp/` bị `.gitignore` bỏ qua. Không xóa file điểm khi chỉ review.

### src/main.rs: nơi chương trình bắt đầu

Nguồn: `src/main.rs`, dòng 1–18.

```rust
   1 | use bevy::prelude::*;
   2 |
   3 | mod camera;
   4 | mod config;
   5 | mod game;
   6 | mod player;
   7 | mod scene;
   8 |
   9 | fn main() {
  10 |     let mut app = App::new();
  11 |
  12 |     app.add_plugins(DefaultPlugins);
  13 |     app.add_plugins(game::GamePlugin);
  14 |     app.add_plugins(camera::GameCameraPlugin);
  15 |     app.add_plugins(scene::ScenePlugin);
  16 |     app.add_plugins(player::PlayerPlugin);
  17 |     app.run();
  18 | }
```

- Dòng 1: `use` đưa tên vào phạm vi; `bevy::prelude::*` chọn nhóm tên thông dụng, `::` nối các thành phần đường dẫn, `*` là glob import, không phải phép nhân ở đây. Xem [[Knowledge/Rust/use|use]] và [[Knowledge/Rust/Glob import|glob import]].
- Dòng 3–7: `mod camera;` khai báo module; compiler tìm file module tương ứng trong `src/`. Mỗi tên là một phần tổ chức code, không tự chạy chức năng cho tới khi được đăng ký. Xem [[Knowledge/Rust/Module|module]].
- Dòng 9: `fn main()` là điểm vào; `()` là danh sách tham số rỗng, `{}` bao thân hàm. Xem [[Knowledge/Rust/main|main]] và [[Knowledge/Rust/Function|function]].
- Dòng 10: `let` tạo biến, `mut` cho phép thay đổi; `App::new()` gọi hàm gắn với kiểu `App`. Dấu `;` kết thúc câu lệnh. Khác JavaScript, tính thay đổi được khai báo rõ và Rust kiểm tra quyền truy cập khi biên dịch.
- Dòng 12: `DefaultPlugins` đăng ký tập chức năng nền của Bevy. Dòng 13–16 thêm cấu hình trạng thái/UI, camera, cảnh và nhân vật. Thứ tự gọi cấu hình không có nghĩa mọi system cập nhật mặc nhiên chạy theo đúng thứ tự đó; hãy xem các ràng buộc `.after(...)` và trạng thái trong task 18.
- Dòng 17: `run()` bắt đầu vòng chạy ứng dụng và xử lý các lần cập nhật cho đến khi kết thúc. Nó không chỉ gọi một lần từng hàm gameplay. Xem [[Knowledge/Bevy/Startup|Startup]], [[Knowledge/Bevy/Update|Update]] và [[Knowledge/Game-Development/Frame|frame]].

### Các file cấu hình và dữ liệu quanh mã nguồn

Nguồn: `.gitignore`, dòng 1–8.

```text
   1 | /target
   2 | bevy
   3 | !/.context/Knowledge/Bevy/
   4 | .DS_Store
   5 | /.context/.obsidian/workspace.json
   6 | /tmp/
   7 | /highscore.txt
   8 | /highscore.tmp
```

`/target` bỏ qua kết quả build tại root; `bevy` bỏ qua các đường dẫn tên bevy, còn dòng `!/.context/Knowledge/Bevy/` giữ các note kiến thức có tên đó. `.DS_Store` là dữ liệu Finder; file workspace Obsidian chứa trạng thái giao diện cá nhân; `tmp/` chứa file tạm; hai file điểm là dữ liệu cục bộ của lượt chơi. `Cargo.lock` do Cargo quản lý, ghi các package và quan hệ dependency được chọn, không phải nơi đặt luật chơi. Các file trong `.context/Board/` là yêu cầu/trạng thái task, `.context/Knowledge/` là kiến thức, còn `Templates/sample.png` là ảnh tham khảo; game hiện tạo hình khối từ code thay vì đọc ảnh đó làm texture.

## Nguồn và giới hạn kiểm tra

Đã đối chiếu tĩnh với các file trong `source_paths` ngày 2026-12-01; ví dụ số được tính từ hằng số và công thức trong code hiện tại. Chưa coi việc đọc mã là bằng chứng đã chạy hoặc kiểm tra giao diện. Số dòng và hành vi có thể thay đổi sau khi sửa code.

[[Codebase/Review theo task/02 - Chỉnh góc camera và vùng nhìn|Task 02]] →
