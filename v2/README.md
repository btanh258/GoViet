# Gõ Việt 2.0.0 cho Windows x64

[Hướng dẫn sử dụng](../dist/Huong-dan.txt) · [English guide](../dist/Guide-English.txt)

## Chuyển từ 1.x

Dùng Cập nhật trong bản cũ để thay EXE tại chỗ và tự dọn bộ gõ Windows đã cài. Bản 2.0 mở độc lập không tự gỡ 1.x. Nếu Windows hỏi UAC, cấp quyền để gỡ đăng ký và dọn GoViet32.dll, GoViet64.dll trong Program Files\GoViet. Việc này ảnh hưởng đến mọi tài khoản dùng bộ gõ cũ trên máy. Gõ Việt chuyển sang ENG (US), đặt làm mặc định nếu chính bộ gõ cũ là mặc định và giữ các bàn phím khác.
DLL đang dùng có thể phải chờ Windows khởi động lại. Gõ Việt không ép khởi động lại hoặc đóng ứng dụng khác. Giữ EXE tại chỗ để Gõ Việt kiểm tra ở lần đăng nhập sau. Nếu từ chối UAC, Gõ Việt sẽ thử dọn lại ở lần mở sau. Tệp lạ hoặc không xác minh được sẽ được giữ lại.

## Các trường hợp cần thử

| Nơi thử | Thao tác | Kết quả mong đợi |
| --- | --- | --- |
| Notepad | Nhập \`Ảnh sao đêm cho con.\` rồi nhấp giữa hoặc cuối \`Ảnh\`. Nhấn \`s\` trong Telex hoặc \`1\` trong VNI. | \`Ánh sao đêm cho con.\` và giữ vị trí con trỏ |
| Ô nhập hỗ trợ sửa từ cũ | Nhấp ngay sau \`day\`, bấm \`d\` rồi \`a\` trong Telex | \`đây\` |
| Ô nhập hỗ trợ vùng chọn | Bật Khôi phục chữ gốc, chọn \`éc\`, nhấn Esc rồi Backspace | \`esc\` rồi \`éc\` |
| Everything | Gõ \`Gox Vieetj\`, Space và Backspace | Gõ được dấu, chèn và xóa khoảng trắng |
| Desktop và File Explorer | Đổi tên tệp mẫu bằng F2, nhập tiếng Việt rồi Esc | Hủy đổi tên, giữ tên ban đầu |
| Codex | Thử \`treen\` trong ô trống sau khi vừa xóa bản nháp | \`trên\` hoặc \`Trên\` nếu bật tự viết hoa |

## Giới hạn

Ứng dụng chạy ở khay để xử lý phím. Khi thoát hẳn, 2.0 dừng gõ. Cửa sổ đang chạy quyền quản trị có thể cần Gõ Việt cùng mức quyền. Tránh bật thêm bộ gõ khác cùng lúc.

Sau khi nhấp chuột hoặc di chuyển con trỏ, phím sửa có thể yêu cầu đọc vùng chữ gần con trỏ hoặc một phần dòng hiện tại qua Windows UI Automation và Win32. Phần này được xử lý cục bộ. Không dùng clipboard. Bỏ qua ô được nhận diện là mật khẩu. Ô không hỗ trợ, ô gợi ý trên thanh địa chỉ hoặc ứng dụng phản hồi quá chậm có thể cần chọn từ rồi gõ lại. Mỗi yêu cầu sửa có thời hạn 42 ms.

## Build từ mã nguồn

Dùng Rust MSVC x64 và Windows SDK trong thư mục \`v2\`. Dự án dùng chung \`../telex\`, \`../shortcuts.rs\` và \`../flyout.rs\` với nhánh 1.x.

\`\`\`powershell
cargo test --locked -- --test-threads=1
cargo test --locked -p telex
cargo clippy --locked --all-targets -- -D warnings
cargo build --locked --release
\`\`\`

Tệp đầu ra là \`target/release/goviet.exe\`. Không cần build thư mục \`ime\`.
