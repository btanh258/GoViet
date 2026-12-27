# Gõ Việt Portable
<!-- impeccable:product-schema 1 -->

## Platform
Windows x64. Môi trường kiểm thử chính là Windows 11 x64.

## Stack
Rust, Win32 và Windows UI Automation. Tệp GoViet.exe chứa bộ xử lý phím, giao diện và mô hình ngôn ngữ. Hộp chọn tệp của Windows có thể chạy trong một tiến trình tạm của cùng tệp EXE.

## Users
Người dùng bàn phím máy tính cần gõ tiếng Việt và tiếng Anh, chuyển chế độ nhanh và giữ thiết lập giữa các phiên.

## Product Purpose
Gõ trực tiếp bằng Telex hoặc VNI trong các ô nhập tương thích. Người dùng cũng có thể soạn và sao chép trong Gõ thử. Ứng dụng chạy từ một tệp, thu vào khay và dừng xử lý phím khi người dùng chọn Thoát ứng dụng.

## Capabilities and Constraints

### Gõ và sửa chữ

- Ưu tiên phản hồi nhanh, ít bộ nhớ khi chạy ở khay. Chỉ thay phần chữ cần sửa. Đo độ trễ xử lý phím, kích thước EXE, bộ nhớ và CPU khi chờ.
- Khi bật Bộ gõ, dùng ENG (US) cho phiên hiện tại, giữ nguyên bàn phím mặc định của Windows. Ghi nhớ lựa chọn của người dùng. Khởi động cùng Windows và quyền quản trị là hai tùy chọn riêng.
- Alt + Z mặc định đổi V/E. Telex và VNI dùng chung tùy chọn và phím tắt. VNI dùng hàng số phía trên, giữ nguyên bàn phím số. Nhấn 0 để bỏ dấu thanh. Trong Telex, gõ ww ở đầu từ để lấy w. Backspace gỡ từng lớp dấu trước khi xóa chữ. Giữ khả năng đổi phím thực hiện thao tác.
- Cho phép bật tắt riêng sửa chính tả, tự thêm dấu, tự viết hoa đầu câu và gõ liền có dấu. Ưu tiên mã gõ tắt cá nhân. Nhận diện một số cụm Việt–Anh theo ngữ cảnh trong Telex. Hỗ trợ hoàn tác sau Space. Không tự viết hoa sau dấu phẩy, chấm phẩy hay hai chấm thông thường.
- Xử lý văn bản tại máy. Khi sửa từ cũ, chỉ đọc phần văn bản cần thiết trong ô hỗ trợ. Giữ bản nháp trong phiên và khi cập nhật. Không lưu bản nháp vào thiết lập hoặc bản sao lưu.

### Tùy chỉnh và dữ liệu

- Giao diện tiếng Việt hoặc tiếng Anh độc lập với chế độ V/E. Mặc định chọn chủ đề theo mùa, cho phép giữ một trong sáu chủ đề. Màu sáng, tối và theo hệ thống là lựa chọn riêng. Xem [quy tắc giao diện](DESIGN.md).
- Từng tính năng có chú thích ngắn, hướng dẫn, ví dụ và cách hoàn tác khi có. Phím tắt do ứng dụng cung cấp có thể đổi, kiểm tra trùng, lưu theo tài khoản và đặt lại.
- Bảng gõ tắt dùng hai cột và hỗ trợ TXT UTF-8 dạng `mã=nội dung`. Tự lưu thay đổi hợp lệ sau 350 ms hoặc khi rời ô, giữ giá trị cũ khi hàng đang sửa dở. Hỏi xác nhận trước khi xóa. Dấu câu và ký hiệu có thể kết thúc mã.
- Sao lưu thủ công và tự động dùng chung tên `GoViet.gvbackup`. Tệp nén chứa thiết lập, phím tắt và bảng gõ tắt. Cho phép đọc bản sao lưu có tên cũ. Hỏi riêng trước khi áp dụng thiết lập hệ thống khi khôi phục.
- Cập nhật từ GitHub kiểm tra phiên bản và SHA-256. Cập nhật thủ công sau khi người dùng xác nhận. Khi bật cập nhật tự động, kiểm tra mỗi 24 giờ và đợi 10 giây không có hoạt động chuột hoặc bàn phím trước khi chuyển phiên.

[Hướng dẫn sử dụng](README.md) · [Kiểm thử và giới hạn](TESTING.md)
