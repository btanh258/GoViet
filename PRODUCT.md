# Gõ Việt
<!-- impeccable:product-schema 1 -->

## Platform
Windows 11 x64

## Stack
Rust cho toàn bộ ứng dụng, với API Win32 và Text Services Framework của Windows.

## Users
Người dùng bàn phím máy tính cần gõ văn bản tiếng Việt và tiếng Anh.

## Product Purpose
Gõ Telex, chuyển Anh/Việt và chạy nền. Người dùng có thể gõ thử tiếng Việt và sao chép ngay trong ứng dụng. Từ 1.1, người dùng có thể sửa chính tả, tự thêm dấu, nhận gợi ý dựa trên ngữ cảnh và bỏ dấu thanh bằng Backspace.

## Capabilities and Constraints
Ưu tiên xuyên suốt các phiên bản là nhanh, mượt, gọn nhẹ và thân thiện. Đo độ trễ xử lý phím, dung lượng bản phát hành, bộ nhớ và CPU khi chờ. Tránh xử lý nền theo chu kỳ và thay thế văn bản thừa. Giữ luồng gõ thử và chuyển bàn phím đơn giản.

Xử lý tại máy. Các tính năng hỗ trợ nhập liệu phải có tùy chọn bật tắt riêng, ghi nhớ lựa chọn, áp dụng cho ô thử và bộ gõ Windows. Không ghi văn bản đã gõ vào cấu hình. Giữ cách hoàn tác nhanh và tôn trọng lựa chọn gõ thủ công.


Từ V1.2, mỗi tính năng mới phải có mô tả ngắn khi rê chuột, mục hướng dẫn chi tiết với ví dụ, cách hoàn tác nếu có và phạm vi áp dụng. Phím tắt do Gõ Việt cung cấp phải đổi được, kiểm tra trùng, lưu theo tài khoản và đặt lại được. Hiển thị phím thực tế của người dùng trong chú thích và hướng dẫn. Phân biệt với phím hệ thống và quy tắc nhập liệu.

Từ V1.3, mặc định chuyển chế độ Gõ Việt bằng Alt + Z, hiển thị V hoặc E theo chế độ. Tách cài đặt gõ khỏi quản lý dữ liệu. Bảng gõ tắt có hai cột, nhập và xuất TXT UTF-8 dạng mã=nội dung. Luôn đưa bảng này vào bản sao lưu đầy đủ. Cá nhân hóa chỉ học từ gợi ý được người dùng chọn khi bật, có nút xóa riêng. Không tự cài, thay bàn phím mặc định, tự cập nhật hoặc tải dữ liệu người dùng.

Từ V1.3.1, gõ ww thành w ở đầu từ và ưu tiên bỏ dấu khi xóa là quy tắc Telex cố định trong chế độ tiếng Việt. Không thêm công tắc cho hai quy tắc này. Vẫn cho phép đổi phím thực hiện thao tác xóa dấu.

Từ V1.4, Bật Portable cho phép gõ trong ô tương thích khi đang dùng ENG (US) mà không cần quyền quản trị. Chỉ bật theo yêu cầu trong phiên hiện tại. Bảng gõ tắt tự lưu sau 350 ms hoặc khi rời ô, giữ giá trị cũ nếu hàng đang sửa dở và xóa ngay khi bấm Xóa. Dấu câu và ký hiệu kết thúc mã gõ tắt. Không viết hoa sau dấu phẩy, chấm phẩy hay hai chấm thông thường.

VNI và Telex có nút chọn riêng, dùng chung tùy chọn và phím tắt. VNI dùng hàng số phía trên, giữ nguyên bàn phím số. A1 thành Á và 0 bỏ dấu thanh. Khi gõ lặp số, Backspace khôi phục chữ có dấu. Lưu kiểu gõ theo tài khoản và đưa vào sao lưu đầy đủ.

V1.5 bổ sung giao diện Anh/Việt, tùy chọn khởi động riêng cho Portable và khay Windows, cập nhật qua GitHub có bước xác nhận và kiểm tra SHA-256. Không tự tải cập nhật hoặc truyền văn bản người dùng.
