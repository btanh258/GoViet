# Gõ Việt Portable 2.0.7

Bộ gõ Telex và VNI viết bằng Rust cho Windows x64. Mở một tệp EXE, gõ trực tiếp bằng ENG (US) và điều khiển qua biểu tượng ở khay.

[Tải Gõ Việt Portable](https://github.com/btanh258/GoViet/releases/latest) · [Hướng dẫn](dist/Huong-dan.txt) · [English guide](dist/Guide-English.txt) · [Biên dịch và kiểm thử](TESTING.md)

## Bắt đầu

Mở GoViet.exe trong thư mục bạn có quyền ghi. Chọn Telex hoặc VNI, bật Bộ gõ và chọn Tiếng Việt. Gõ Việt dùng ENG (US) và chạy ở khay. Bấm X để thu vào khay, nhấp một lần lên biểu tượng để đổi V/E hoặc nhấp đúp để mở cửa sổ. Thoát ứng dụng sẽ dừng bộ gõ.

Trong Cài đặt → Giao diện → Chủ đề, chọn một trong sáu chủ đề cố định hoặc giữ mặc định Theo mùa. Ứng dụng tự đổi vào ngày 1 của các tháng lẻ theo giờ máy. Lần lượt là Tết Việt, Hoa ban Tây Bắc, Biển mùa hè, Thu lá vàng, Trung thu và Giáng sinh. Chọn màu sáng, tối hoặc theo Windows. Ở khay, chữ V trong ô vuông bo góc báo chế độ tiếng Việt, chữ E trong ô vuông cùng dáng và khác màu báo chế độ tiếng Anh. Màu biểu tượng thay đổi theo chủ đề. Hình minh họa tự ẩn khi ô Gõ thử có hơn hai dòng.

Bấm phải biểu tượng ở khay để mở menu. Dấu tích cho biết tính năng đang bật. Dùng phím ↑ hoặc ↓ để chọn, Enter để thực hiện và Esc để đóng.

## Dùng bản Portable

Gõ Việt Portable chạy từ một tệp EXE. Khi bật Bộ gõ, ứng dụng yêu cầu chuyển sang ENG (US) cho phiên hiện tại. Bàn phím mặc định của Windows vẫn giữ nguyên. Bạn có thể bật Khởi động cùng Windows trong Cài đặt → Hệ thống. Quyền quản trị là tùy chọn, thường chỉ cần khi gõ trong ứng dụng chạy quyền quản trị.

Để chuyển sang máy khác, chọn Sao lưu tất cả để tạo GoViet.gvbackup rồi mang theo tệp đó và GoViet.exe. Mở ứng dụng trên máy mới và chọn Khôi phục. Nếu không dùng nữa, tắt Khởi động cùng Windows, thoát từ khay rồi xóa EXE. Dùng Xóa thiết lập trước khi thoát nếu muốn xóa dữ liệu trong ứng dụng.

## Thử gõ

Telex dùng Tieengs Vieetj, VNI dùng Tie61ng Vie65t. Kết quả là Tiếng Việt. Alt + Z đổi V/E theo mặc định. Trong ô hỗ trợ, nhấp vào Ảnh và gõ s hoặc 1 để đổi thành Ánh. Backspace gỡ từng lớp dấu. Nhấn F1 để xem thêm cách gõ. Phím tắt có thể đổi trong ứng dụng.
Với Telex, bật Gõ liền có dấu rồi gõ “theem theme” và nhấn Space để có “thêm theme”. Gõ “theem theem” để viết “thêm thêm”. Nhấn Backspace ngay sau Space để hoàn tác.
Khi đổi tên tệp bằng F2, với phím tắt mặc định, Esc lần đầu trả từ vừa chuyển dấu về phím gốc (Việt → Vieetj hoặc Vie65t). Esc lần hai hủy đổi tên. Nếu từ đang gõ đã ở dạng gốc, Esc hủy ngay.

Gõ Việt có thể đọc một đoạn chữ quanh con trỏ trong ô hỗ trợ để sửa từ cũ. Xử lý diễn ra trên máy, không dùng clipboard cho thao tác này. Nếu ứng dụng không cho truy cập hoặc phản hồi chậm, chọn từ và nhập lại.

## Gõ tắt tiếng Việt

Trong **Gõ tắt**, bấm **+ Thêm** hoặc bấm vào một hàng để sửa rồi chọn **Áp dụng**. Bấm tiêu đề cột để sắp xếp, bấm lại để đảo thứ tự. Tìm theo mã hoặc nội dung, có dấu hoặc không dấu. Cuộn chuột hoặc kéo thanh cuộn để xem thêm. Bấm biểu tượng thùng rác rồi kiểm tra mã và nội dung trước khi xác nhận. Chọn Hủy hoặc nhấn Esc để giữ lại. Xuất TXT vẫn lấy toàn bộ bảng.

Với mã dc=được, gõ dc rồi nhấn Enter sẽ đổi thành được trước khi gửi hoặc xuống dòng, không thêm dấu cách. Shift + Enter giữ chức năng của ứng dụng. Ctrl + Enter và Alt + Enter được chuyển thẳng cho ứng dụng. Khả năng nhận phím phụ thuộc vào ô nhập.

Mã gõ tắt nhận chữ tiếng Việt. Gõ ddc (Telex) hoặc d9c (VNI) ở cột mã để có đc. Đặt nội dung là được. Khi gõ Đc rồi nhấn Space, Gõ Việt sẽ nhập Được. Nhấn Backspace ngay để trở lại Đc.

dc và đc là hai mã khác nhau. Đc và đc là cùng một mã vì bảng không phân biệt hoa thường. Nếu có cả đc và ddc, Gõ Việt ưu tiên chữ đang hiện là đc. Khi không có đc, mã phím ddc vẫn hoạt động. Để nhập nguyên mã phím trong bảng, chuyển sang E hoặc dán mã.

Khi nhập hoặc xuất TXT, bấm **Duyệt** để chọn tệp bằng Windows. Kiểm tra thư mục và tên tệp rồi bấm **Mở tệp** hoặc **Lưu tệp**. Bấm đúp dòng `..` để về thư mục cha.

## Dữ liệu và mã nguồn

Thiết lập, phím tắt và bảng gõ tắt nằm trong HKCU\Software\GoViet. Sao lưu tất cả và Sao lưu tự động dùng chung tên GoViet.gvbackup. Bạn chỉ cần chọn thư mục. Tệp được nén, không mã hóa. Sao lưu tự động mặc định tắt. Khi bật, ứng dụng cập nhật cùng một tệp mỗi khi lưu thiết lập và trước khi cập nhật. Khôi phục vẫn đọc được các tệp .gvbackup tên cũ. Bảng gõ tắt hỗ trợ nhập và xuất TXT.

Mã ứng dụng nằm trong [src](src/), bộ xử lý Telex và VNI trong [telex](telex/). Chạy `cargo build --release --locked` từ thư mục gốc để tạo `target/release/goviet.exe`. Xem [hướng dẫn kiểm thử](TESTING.md).

## Giao diện

![Gõ thử](docs/preview.png)
![Cài đặt giao diện bằng tiếng Anh](docs/settings-en.png)

## Dữ liệu ngôn ngữ

Bộ nhận diện có 6.467 mục khác nhau. Trong đó 3.111 mục bổ sung ở [supplement.txt](telex/src/supplement.txt) giúp nhận diện cách viết, không tham gia xếp hạng tần suất. Danh sách bổ sung được tách, chuẩn hóa và lọc từ Wiktionary tiếng Việt qua [Nối từ tiếng Việt](https://github.com/banhmi-collab/noi-tu-tieng-viet), chia sẻ theo [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Xem nguồn và phiên bản dữ liệu trong [Nguồn dữ liệu](dist/Nguon-du-lieu.txt) và cách tạo lại bằng Rust trong [tools/lexicon.rs](tools/lexicon.rs).

Mô hình thống kê trong `telex/src/lex.bin` và `context.bin` dùng 3.356 mục từ, 15.134 cụm hai từ và 6.850 cụm ba từ. Xếp hạng dựa trên tần suất và tối đa hai từ trước đó. Các quy tắc trong `smart.rs` xử lý lỗi thường gặp, đảo phím và một số trường hợp nhập nhằng. Mô hình nền không huấn luyện lại từ nội dung người dùng. Không bảo đảm khôi phục đúng mọi câu thiếu dấu.

Dữ liệu tổng hợp từ [Tatoeba](https://tatoeba.org/en/downloads) theo [CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/) và mẫu hội thoại riêng trong `tools/conversation.txt`. [Danh sách tác giả và nguồn](dist/Nguon-du-lieu.txt) cần được gửi kèm bản chạy. Đã có sẵn các tệp mô hình để biên dịch offline.

Để tạo lại mô hình, giải nén tệp TSV có thông tin tác giả ghi trong tệp nguồn, chuẩn hóa Unicode NFC và lưu ở `target/vie.tsv`. Từ thư mục dự án, chạy `rustc --edition=2021 -O tools/train.rs -o target/train.exe` và `target/train.exe target/vie.tsv`. Bản xuất tuần 26/12/2026 có SHA-256 `FE7BAA395AAC3C5930E5D8AFA7F05790E6E647AF3EDC2ACC84E75EC3B49E6563` trước khi giải nén. Dữ liệu xuất tuần khác có thể cho kết quả khác.
