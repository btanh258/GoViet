# Gõ Việt Portable 2.0.1 cho Windows x64

[Hướng dẫn sử dụng](dist/Huong-dan.txt) · [English guide](dist/Guide-English.txt)

## Các trường hợp cần thử

| Nơi thử | Thao tác | Kết quả mong đợi |
| --- | --- | --- |
| Notepad | Nhập `Ảnh sao đêm cho con.` rồi nhấp giữa hoặc cuối `Ảnh`. Nhấn `s` trong Telex hoặc `1` trong VNI. | `Ánh sao đêm cho con.` và giữ vị trí con trỏ |
| Ô nhập hỗ trợ sửa từ cũ | Nhấp ngay sau `day`, bấm `d` rồi `a` trong Telex | `đây` |
| Ô nhập hỗ trợ vùng chọn | Bật Khôi phục chữ gốc, chọn `éc`, nhấn Esc rồi Backspace | `esc` rồi `éc` |
| Everything | Gõ `Gox Vieetj`, Space và Backspace | Gõ được dấu, chèn và xóa khoảng trắng |
| Desktop và File Explorer | Nhấn F2, nhập Vieetj hoặc Vie65t, nhấn Esc hai lần | Việt trở về phím gốc, sau đó hủy đổi tên. Với abc, một lần Esc hủy ngay. Đuôi tệp vẫn giữ nguyên |
| Codex | Thử `treen` trong ô trống sau khi vừa xóa bản nháp | `trên` hoặc `Trên` nếu bật tự viết hoa |
| Windows Search | Khi có đuôi gợi ý, gõ Banr, Gox trong Telex hoặc Go4 trong VNI | Bản, Gõ và Gõ |
| Edge, GitHub | Gõ ons khi có đuôi được chọn trên thanh địa chỉ, gox trong ô tìm kiếm | ón, gõ |
| Khay hệ thống | Gán Alt + Shift để đổi V/E, bấm X, nhấn và thả hai phím, sau đó thử Alt + Shift + chữ | Đổi đúng một lần khi thả cả hai phím, tổ hợp ba phím không đổi chế độ |
| Ô trò chuyện | Thêm dc=được và đc=được. Nhập dc rồi Enter, Đc rồi Space rồi Backspace | Gửi được một lần, không kèm khoảng trắng. Được trở về Đc |
| Desktop | Thu nhỏ tất cả cửa sổ, gõ sa khi chưa chọn ô nhập | Không hiện ô soạn nổi của Gõ Việt |

## Kiểm tra Hướng dẫn

Cuộn bằng bánh xe khi con trỏ ở ô tìm kiếm, trên một dòng hoặc trên thanh cuộn. Kéo đến cuối danh sách rồi cuộn trở lên. Tất cả các dòng phải di chuyển cùng nhau. Chọn Đổi tên tệp, tìm “xoa tung lop dau”, sau đó xóa từ khóa. Lặp lại ở giao diện tiếng Anh. Bài guide_scroll_repaints_every_visible_topic kiểm tra vị trí và thông báo vẽ lại của từng nút.

## Giới hạn

Ứng dụng chạy ở khay để xử lý phím. Khi thoát hẳn, ứng dụng dừng gõ. Cửa sổ đang chạy quyền quản trị có thể cần Gõ Việt cùng mức quyền. Tránh bật thêm bộ gõ khác cùng lúc.

Sau khi nhấp chuột hoặc di chuyển con trỏ, phím sửa có thể yêu cầu đọc vùng chữ gần con trỏ hoặc một phần dòng hiện tại qua Windows UI Automation và Win32. Phần này được xử lý cục bộ. Không dùng clipboard. Bỏ qua ô được nhận diện là mật khẩu. Ô không hỗ trợ, ô gợi ý trên thanh địa chỉ hoặc ứng dụng phản hồi quá chậm có thể cần chọn từ rồi gõ lại. Mỗi yêu cầu sửa có thời hạn 42 ms.

## Biên dịch và kiểm thử

Dùng Rust MSVC x64 và Windows SDK. Chạy từ thư mục gốc.

~~~powershell
cargo fmt --all -- --check
cargo test --workspace --locked -- --test-threads=1
cargo clippy --workspace --locked --all-targets -- -D warnings
cargo build --locked --release
cargo run --locked --release -p telex --example bench
~~~

Tệp đầu ra là target/release/goviet.exe. Các bài thử mặc định dùng cửa sổ thử riêng và dữ liệu cấu hình tạm. Bài thử giao diện tạo ảnh BMP trong target. Bài thử đổi tên dùng điều khiển danh sách Windows thật. Everything dùng ô Edit với thanh công cụ mô phỏng. Bài thử gợi ý trình duyệt và Windows Search mô phỏng vùng chọn. Cần thử lại trong ứng dụng đích khi có thay đổi về cách nhận tiêu điểm hoặc xử lý phím.

Các bài thử bổ sung có đánh dấu ignore. Chỉ chạy từng bài khi có đủ điều kiện ghi trong mã. Bài release_handoff dùng GOVIET_TEST_PREVIOUS trỏ tới EXE bản trước. Bài validate_local_table và validate_local_backup chỉ đọc tệp từ GOVIET_TEST_TABLE và GOVIET_TEST_BACKUP. Bài published cần đúng bản đang phát hành trên GitHub.
