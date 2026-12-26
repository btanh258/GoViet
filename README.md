# Gõ Việt

Bộ gõ tiếng Việt gọn nhẹ cho Windows 11 x64, viết bằng Rust. Hỗ trợ Telex và VNI, gõ trực tiếp trong ứng dụng khác, sửa dấu từng lớp và tự sửa chính tả.

[**Tải bản mới nhất**](https://github.com/btanh258/GoViet/releases/latest) · [Hướng dẫn tiếng Việt](dist/Huong-dan.txt) · [English guide](dist/Guide-English.txt)

<p>
  <img src="docs/preview.png" width="48%" alt="Gõ Việt với Telex và VNI">
  <img src="docs/settings-en.png" width="48%" alt="Gõ Việt settings in English with the dark theme">
</p>

## Bắt đầu

1. Tải gói ZIP trong mục Releases. Giải nén vào một thư mục cố định mà bạn có quyền ghi, rồi mở `GoViet.exe`.
2. Chọn **Tiếng Việt** và **Telex** hoặc **VNI**. Thử `Tieengs Vieetj` hoặc `Tieng61 Viet65` để được **Tiếng Việt**.
3. Để gõ trong ứng dụng khác, chọn một trong hai cách dưới đây. Dùng **Alt + Z** để chuyển giữa V và E. Trong **Cài đặt → Giao diện**, bấm nút quả địa cầu để chọn **Tiếng Việt** hoặc **English** cho giao diện. Chế độ nhập V/E vẫn giữ nguyên.

### Thao tác trong 1.7.9

Khi đã cài bộ gõ Windows, mở Cài đặt → Dữ liệu và phiên bản → Kiểm tra DLL để xem phiên bản trên đĩa và ứng dụng nào đang giữ từng bản trong phiên đăng nhập này. Gõ Việt kiểm tra sau khi thay DLL và khi khởi động ứng dụng. Nếu bạn tắt khởi động cùng Windows, sau khi thay DLL ứng dụng sẽ hẹn kiểm tra một lần khi đăng nhập tiếp theo. Danh sách ứng dụng chỉ hiển thị tại máy.

Các ứng dụng giữ DLL cũ nằm ở đầu bảng. Dùng con lăn, kéo thanh cuộn hoặc nhấn Page Up, Page Down, Home và End để xem danh sách. Phiên bản đã cài và nút Đóng luôn hiện khi cuộn.

Sau khi cập nhật, ứng dụng mới mở sẽ nạp DLL mới. Hãy lưu công việc rồi thoát hẳn và mở lại ứng dụng còn giữ bản cũ. Với Windows Search hoặc ứng dụng chạy nền, bạn có thể đăng xuất và đăng nhập lại. Khởi động lại máy để Windows dọn các tệp cũ đã hẹn xóa. Gõ Việt không tự đóng ứng dụng, đăng xuất hoặc khởi động lại máy.

Nhấp chuột phải vào biểu tượng khay và chọn **Gõ liền có dấu**, hoặc bật **Cài đặt → Nhập liệu → Gõ liền có dấu** để giữ dấu khi kéo dài nguyên âm. Thử `haifiiiii` với Telex hoặc `hai2iiiii` với VNI để được **hàiiiiii**. Trong Telex, gõ thêm a, e hoặc o một lần sau dấu thanh để tạo dấu mũ. Gõ thêm lần nữa để kéo dài nguyên âm. Thử bese → bế, besee → béee, mofo → mồ, mofoo → mòoo. Cách gõ bees → bế và moof → mồ vẫn dùng được. Gõ Việt nhận diện nhiều từ tiếng Anh như windows, release và keyboard ngay trên máy. Nếu từ chưa được nhận diện, nhấn Esc trước khi cách để lấy lại phím gốc.

Trong **Cài đặt → Dữ liệu và phiên bản**, bấm **Mở GitHub** để xem mã nguồn và các bản phát hành. Bấm chuột phải vào biểu tượng ở khay để mở menu hoặc thoát ứng dụng.

Mở Hỗ trợ gõ hoặc Cài đặt → Nhập liệu để chỉnh sửa chính tả, thêm dấu, viết hoa và gõ liền. Hệ thống quản lý khởi động, quyền quản trị và gỡ bộ gõ. Dữ liệu và phiên bản chứa sao lưu, khôi phục và cập nhật. Bấm mặt trời hoặc mặt trăng để đổi nhanh màu giao diện.

Phím mặc định đổi Việt / Anh là Alt + Z. Muốn dùng Alt + Shift, mở Phím tắt → Đổi Việt / Anh, nhấn rồi thả cả hai phím. Nếu nhấn thêm một phím khác, Gõ Việt không đổi chế độ. Nếu Windows cũng dùng tổ hợp này để đổi bàn phím, hãy chọn tổ hợp khác trong Gõ Việt.

Trong PowerPoint, bật Portable với ENG (US), chọn V và bấm vào trong khung tiêu đề để hiện con trỏ nhập chữ. Thử Anhs sao ddeem với Telex hoặc Anh1 sao d9e6m với VNI để được Ánh sao đêm. Khi chỉ chọn viền khung, Gõ Việt không sửa chữ.

| | Portable | Cài vào Windows |
|---|---|---|
| Bắt đầu | Bật **Portable** để tự chuyển sang ENG (US) | Xác nhận đặt Gõ Việt làm mặc định khi cài |
| Quyền quản trị | Không cần | Cần để cài và gỡ |
| Gõ khi đã thoát ứng dụng | Không | Có |
| Sửa từ cũ bằng chuột | Chỉ trong ô thử | Có trong ứng dụng tương thích TSF |
| Khởi động cùng Windows | Tự mở ở khay và bật V nếu bạn chọn | Mặc định chỉ mở ở khay sau khi cài. Có thể tắt |

Khi xác nhận cài hoặc chọn Gõ thử → Bật lại → Bật và chọn, Gõ Việt yêu cầu Windows chọn bộ gõ ngay và đặt làm mặc định khi đăng nhập. Khi cài đặt, xác nhận ban đầu có hiệu lực một lần trong 60 giây cho cùng tài khoản. Nếu không xác minh được hoặc dùng tài khoản khác, cửa sổ quyền thường sẽ hỏi lại. Cài xong, bộ gõ chuyển sang chế độ V. Gõ Việt kiểm tra kết quả, giữ các bàn phím khác và không đặt lại mỗi lần mở. Bạn có thể đổi lựa chọn tại Cài đặt Windows → Thời gian & ngôn ngữ → Nhập → Cài đặt bàn phím nâng cao.

Bộ gõ đã cài ưu tiên ghi trực tiếp trong ô hỗ trợ để giữ từ cuối khi chưa nhấn Space. Ô không hỗ trợ vẫn dùng chế độ soạn tạm và có thể gạch chân từ đang gõ. Cách hoàn tác tùy ứng dụng. Gõ Việt bỏ qua vùng biểu tượng trên màn hình nền. Nhấn F2 để gõ trong ô đổi tên tệp.

Khi cài hoặc bấm Bật lại và xác nhận, ứng dụng tự chuyển sang Gõ Việt và đặt làm mặc định. Nếu Windows phản hồi chậm, ứng dụng thử kích hoạt lại tối đa năm lần trong khoảng năm giây. Sau khi xác nhận cả hai trạng thái, ứng dụng ẩn ENG/VIE và thanh ngôn ngữ nổi. Ứng dụng kiểm tra thiết lập đã lưu và xem thanh nổi còn xuất hiện hay không. Nếu cần, Gõ Việt thử lại tối đa hai lần rồi báo nếu chưa xác nhận được. Khi đó ENG/VIE có thể vẫn hiện ở thanh tác vụ. Win + Space vẫn mở danh sách bàn phím. Để hiện lại biểu tượng, vào Settings → Time & language → Typing → Advanced keyboard settings và bỏ chọn Use the desktop language bar when it’s available.

Nếu lỡ bấm Space sau trỉ, nhấn Backspace để xóa khoảng trắng rồi gõ een (Telex) hoặc e6n (VNI) để được triển. Dấu thanh tự chuyển theo cụm nguyên âm khi gõ tiếp.

Khi cập nhật trong ứng dụng, Gõ Việt tự thay GoViet32.dll và GoViet64.dll nếu đã cài bộ gõ Windows. Bàn phím mặc định và thiết lập được giữ nguyên. Portable không cài DLL. Nếu đã chép EXE bằng tay hoặc từ chối UAC, bấm Cập nhật để thử lại.

Để dùng Alt + Shift ngoài cửa sổ khi đã cài, giữ ứng dụng cùng phiên bản chạy ở khay. Khi bạn gán tổ hợp này, ứng dụng dùng Raw Input để nhận biết hai phím và hủy thao tác nếu có phím thứ ba. Phần xử lý phím tắt không chuyển phím thành văn bản hay lưu nội dung gõ. Khi khởi động ở khay, Gõ Việt chỉ tạo ô gõ thử và chú giải khi cần. UAC vẫn hiện nếu bạn bật quyền quản trị.

Trong Telex, bật Gõ liền có dấu và thử windows hoặc windowws → windows, release → release. Nhấn Esc trước dấu cách để lấy lại chuỗi phím gốc.

Gõ Telex với cả hai chế độ đều cho test → tét. Muốn lấy lại test, nhấn Esc trước khi cách. Bật Gõ liền có dấu để gõ nmà, kéo dài nguyên âm và nhận diện thêm từ tiếng Anh như windows, release. Khi tắt, bộ gõ xét cấu trúc âm tiết. Với VNI, test giữ nguyên.

Tự thêm dấu giữ cách viết có trong từ điển khi chỉ có dự đoán theo tần suất. Ví dụ, giữ nguyên “tiếng Anh hay sao”, “ăn chao” và “Anh Minh”. Một số cụm quen thuộc vẫn đổi như “xin chao ban” → “xin chào bạn” và “toi di” → “tôi đi”. Nhấn Backspace ngay sau khi tự sửa để hoàn tác.

Tự thêm dấu áp dụng trong Gõ thử, Portable và bộ gõ Windows khi kết thúc từ bằng Space, Enter hoặc dấu chấm, phẩy, chấm than, chấm hỏi, chấm phẩy hay hai chấm. Gõ tắt được xét trước. Tự thêm dấu giữ từ đã có dấu, ưu tiên cụm rõ nghĩa và giữ từ đã đúng hoặc còn nhiều cách hiểu. Ví dụ, “muon” đứng riêng giữ nguyên, còn “toi muon”, “cho muon”, “ve muon” thành “tôi muốn”, “cho mượn”, “về muộn”. Nhấn Backspace ngay sau Space hoặc dấu câu để hoàn tác. Enter vẫn do ứng dụng đích xử lý. Sửa chính tả là tùy chọn riêng.

Nếu phần mềm diệt virus cảnh báo, hãy dừng chạy ứng dụng, giữ tệp cách ly và yêu cầu nhà cung cấp kiểm tra. Không tắt bảo vệ hoặc thêm ngoại lệ. Mã SHA-256 trong mỗi bản phát hành dùng để đối chiếu tệp.

Trong Cài đặt → Giao diện, chọn **Sáng**, **Tối** hoặc **Theo hệ thống**. Theo hệ thống tự đổi màu theo chế độ ứng dụng của Windows. Sáng là mặc định. Gõ Việt ghi nhớ hai lựa chọn và đưa chúng vào bản sao lưu.

Bật **Gõ liền có dấu** để viết nmà, đâynè hay Ápdụngchocảcâudàinhưvậyluônnha. Thử nmaf, ddaaynef với Telex hoặc nma2, d9a6yne2 với VNI. Không cần tạo mã gõ tắt. Bộ gõ giữ nguyên các chữ liền nhau. Nếu muốn giữ cách xử lý từ như trước, hãy để mục này tắt.

Khi máy vừa thức dậy hoặc luồng xử lý phím bị trễ lâu, Portable thử kết nối lại, kiểm tra ô nhập và giữ chế độ V/E. Hãy gõ tiếp từ mới. Phần đang gõ dở có thể mất dấu. Ứng dụng không phát lại phím cũ và không thể tự phục hồi nếu tiến trình đã thoát.

Từ bản 1.6.12, các bản mới dùng chung một phiên Gõ Việt trong mỗi phiên đăng nhập Windows. Khi mở lại, ứng dụng tìm cửa sổ đang chạy, kể cả một số bản cũ. Tệp EXE cũ không có cơ chế này nên hãy dùng cùng một đường dẫn để mở và cập nhật. Khi đổi quyền hoặc cập nhật, hai tiến trình có thể cùng tồn tại trong lúc chuyển bản nháp và bàn giao bộ gõ.

Khi cài và gỡ, Gõ Việt tự kiểm tra cả hai DLL 32-bit và 64-bit, chỉ dọn tệp đã xác minh và không cài chồng khi còn DLL cũ bị khóa. Nếu đổi tên được, Gõ Việt chuyển tệp bị khóa sang .dll.pending-delete và hẹn xóa khi khởi động lại. Ứng dụng không tự đóng chương trình khác hoặc khởi động lại máy.

Nếu còn việc dở, Gõ Việt đăng ký GoViet.FinishSetup trong HKCU\Software\Microsoft\Windows\CurrentVersion\RunOnce để kiểm tra một lần khi đăng nhập lại. Giữ GoViet.exe tại chỗ. Chỉ khi còn tệp cần dọn hoặc cần cài tiếp, Windows mới hỏi UAC cho bước này. Nếu bạn từ chối UAC, tệp chưa được xác minh hoặc Windows chặn thao tác, có thể thử lại ở Cài đặt → Hệ thống → Cách gỡ hoặc Cài vào Windows.

Gỡ bộ gõ giữ nguyên trạng thái ẩn ENG/VIE, thiết lập, gõ tắt và bản sao lưu. Gõ Việt yêu cầu các cửa sổ còn giữ bố cục tiếng Việt chuyển sang ENG (US), kể cả cửa sổ quản trị trong lúc gỡ. Khi bật Portable, ứng dụng có thể thử lại một lần khi bạn quay lại cửa sổ còn giữ bố cục cũ. Các bàn phím khác của bạn được giữ nguyên.

Khi gỡ bộ gõ Windows hoặc bật Portable, kể cả lúc đăng nhập, Gõ Việt tự chuyển phiên hiện tại sang ENG (US). Thao tác này giữ nguyên các bàn phím khác và không đặt ENG làm mặc định. Bạn vẫn có thể đổi bàn phím sau đó. Nếu một ứng dụng giữ bố cục cũ, nhấn Win + Space trong ứng dụng đó để chọn ENG (US) hoặc mở lại ứng dụng.

**ENG (US) vẫn gõ được tiếng Việt trong Portable.** Windows nhận bàn phím US, còn Gõ Việt xử lý Telex hoặc VNI. Chỉ dùng một bộ gõ tại một thời điểm. Cửa sổ quyền cao hơn và một số ô nhập tùy chỉnh có thể không tương thích. Portable dùng hook bàn phím và chuột cùng Windows UI Automation để nhận biết ô nhập, chỉ sửa phần vừa gõ và bỏ qua ô được nhận diện là mật khẩu. Tắt Portable khi nhập thông tin nhạy cảm.

Cài bộ gõ Windows sẽ tắt Portable, bỏ khởi động Portable và ẩn các nút Portable. Giữ lại `GoViet.exe` để dùng biểu tượng khay, cài đặt và cập nhật. Khi gỡ bộ gõ, các nút hiện lại với Portable đang tắt.

Khi chưa cài bộ gõ, Gõ Việt nhớ lần bật hoặc tắt Portable gần nhất khi bạn mở bằng tay. Khi tự cập nhật, ứng dụng tiếp tục trạng thái đang chạy và giữ nguyên lựa chọn khởi động cùng Windows. Tắt Portable trong phiên hiện tại vẫn giữ tùy chọn Portable cùng Windows cho lần đăng nhập sau. Sau khi máy bị đơ hoặc thức dậy, Portable tự thử kết nối lại với bàn phím và giữ nguyên V/E.

Để gõ trong cửa sổ quản trị tương thích, chọn Cài đặt → Hệ thống → Quyền quản trị → Áp dụng ngay. Nếu Windows hỏi quyền, chọn Có để chuyển phiên ngay. Hủy UAC lúc bật sẽ giữ phiên cũ. Bỏ chọn để tự mở lại với quyền thường. Gõ Việt chuyển bản nháp và trạng thái Portable trực tiếp trong bộ nhớ, không chuyển lịch sử hoàn tác. Cần dùng cùng tài khoản Windows. Hoàn tất các hàng gõ tắt chưa lưu trước khi đổi quyền.

Quyền quản trị mặc định tắt. Khi đã bật, Windows tiếp tục hỏi UAC vào những lần mở sau, kể cả khi đăng nhập. Bạn có thể chọn Không để chạy quyền thường. Khi khôi phục bản sao lưu, Gõ Việt hỏi riêng trước khi áp dụng quyền quản trị và Portable. Không hỗ trợ màn hình bảo mật UAC.

### Khi chọn Không ở hộp thoại UAC

Công tắc **Quyền quản trị** điều khiển quyền của ứng dụng ở khay. Thao tác thay đổi bộ gõ Windows trong Program Files xin quyền riêng khi cần.

| Tình huống | Kết quả nếu từ chối |
|---|---|
| Mở EXE bình thường khi đã bật Quyền quản trị | Gõ Việt tiếp tục chạy với quyền thường. Lựa chọn đã lưu vẫn bật, lần mở tới Windows sẽ hỏi lại. |
| Đăng nhập với Portable cùng Windows | Tiếp tục chạy ở khay và thử bật Portable trên ENG (US) với quyền thường. |
| Đăng nhập khi đã cài bộ gõ | Ứng dụng ở khay chạy quyền thường. Bộ gõ Windows đã cài vẫn hoạt động độc lập nếu được chọn. |
| Nhấn chuột phải vào EXE và chọn Run as administrator | Windows hủy lần mở đó. Phiên đã chạy trước đó vẫn còn. |
| Vừa bật công tắc Quyền quản trị | Phiên hiện tại tiếp tục, giữ bản nháp và Portable. Lần bật mới chưa được lưu. |
| Khôi phục .gvbackup, đã đồng ý áp dụng nhóm thiết lập hệ thống | Dữ liệu và tùy chọn đã lưu vẫn được giữ. Phiên hiện tại chạy quyền thường. Nếu bản sao lưu bật quyền quản trị, lần sau Windows sẽ hỏi lại. Hủy ngay ở bước chọn nhóm sẽ bỏ qua cả nhóm. |
| Cài bộ gõ Windows | Không cài DLL hoặc đổi bàn phím mặc định. Portable đang bật vẫn chạy. |
| Gỡ bộ gõ Windows | Không gỡ. Trạng thái cài và bàn phím hiện tại được giữ nguyên. |
| Dọn DLL cũ | Không dọn thêm. Lịch xóa đã được Windows nhận trước đó vẫn còn. |
| Cập nhật rồi trở lại quyền quản trị | EXE mới tiếp tục chạy quyền thường. Không hỏi lại ngay để thay DLL trong lần chuyển phiên đó. |
| Cập nhật DLL tự động hoặc thủ công | Hai DLL cũ vẫn còn. Phiên bản EXE và DLL có thể khác nhau. Bấm Cập nhật để thử lại. Không cần gỡ và cài lại. |
| Kiểm tra một lần khi đăng nhập để cài tiếp, dọn tệp hoặc thay DLL | Bỏ qua thao tác cần quyền. Lượt kiểm tra này đã dùng xong. Có thể chủ động chọn Cài vào Windows, Dọn tệp hoặc Cập nhật. |

**Dùng quyền thường** vẫn cho phép gõ ở ứng dụng tương thích, chỉnh thiết lập, gõ tắt, sao lưu và cập nhật EXE trong thư mục có quyền ghi. **Bật lại** và đổi bàn phím mặc định áp dụng cho tài khoản hiện tại, không thay DLL. Trong cửa sổ chạy quyền cao hơn, Windows có thể chặn phím do Portable gửi. [Microsoft giải thích giới hạn của SendInput](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput).

Với Windows Search, chọn ENG (US) và kiểm tra biểu tượng V. Ô tìm kiếm có thể nhận phím trước khi Windows báo xong vị trí nhập. Portable kiểm tra lại ở nền khi mất tín hiệu. Phím đã nhập trước lúc nhận diện được ô sẽ giữ nguyên để tránh sửa nhầm.

Sau khi đổi vị trí con trỏ, Portable chỉ tự viết hoa nếu có thể xác định đầu văn bản, đầu dòng hoặc nhận biết dấu kết câu. Khi thiếu ngữ cảnh, Gõ Việt giữ nguyên chữ bạn gõ.

Nhấn **X** hoặc **Ctrl + M** để thu xuống khay và giữ bản nháp. Bấm biểu tượng ở khay để đổi V/E, bấm đúp để mở cửa sổ hoặc bấm phải để xem menu. Khi khay không khả dụng, ứng dụng thu xuống thanh tác vụ. Để thoát hẳn, dùng menu khay hoặc **Alt + Space → Thoát Gõ Việt**.

## Gõ tắt tiếng Việt

Trong **Gõ tắt**, bấm **+ Thêm** hoặc bấm vào một hàng để sửa rồi chọn **Áp dụng**. Bấm tiêu đề cột để sắp xếp, bấm lại để đảo thứ tự. Tìm theo mã hoặc nội dung, có dấu hoặc không dấu. Cuộn chuột hoặc kéo thanh cuộn để xem thêm. Bấm biểu tượng thùng rác rồi kiểm tra mã và nội dung trước khi xác nhận. Chọn Hủy hoặc nhấn Esc để giữ lại. Xuất TXT vẫn lấy toàn bộ bảng.

Với mã dc=được, gõ dc rồi nhấn Enter sẽ đổi thành được trước khi gửi hoặc xuống dòng, không thêm dấu cách. Shift + Enter giữ chức năng của ứng dụng. Ctrl + Enter và Alt + Enter được chuyển thẳng cho ứng dụng. Khả năng nhận phím phụ thuộc vào ô nhập.

Mã gõ tắt nhận chữ tiếng Việt. Gõ ddc (Telex) hoặc d9c (VNI) ở cột mã để có đc. Đặt nội dung là được. Khi gõ Đc rồi nhấn Space, Gõ Việt sẽ nhập Được. Nhấn Backspace ngay để trở lại Đc.

dc và đc là hai mã khác nhau. Đc và đc là cùng một mã vì bảng không phân biệt hoa thường. Nếu có cả đc và ddc, Gõ Việt ưu tiên chữ đang hiện là đc. Khi không có đc, mã phím ddc vẫn hoạt động. Để nhập nguyên mã phím trong bảng, chuyển sang E hoặc dán mã.

Khi nhập, xuất TXT hoặc sao lưu, khôi phục .gvbackup, bấm **Duyệt** để chọn tệp bằng Windows. Kiểm tra thư mục và tên tệp rồi bấm **Mở tệp** hoặc **Lưu tệp**. Bấm đúp dòng `..` để về thư mục cha.

## Vị trí dữ liệu

- Tệp chạy ở nơi bạn giải nén. Bản cài thêm `GoViet32.dll` và `GoViet64.dll` vào `Program Files\GoViet` rồi đăng ký COM/TSF. Gỡ bằng đúng bản đã cài sau khi chuyển về ENG và đóng các ứng dụng đang dùng bộ gõ.
- Tùy chọn, phím tắt và bảng gõ tắt nằm trong `HKCU\Software\GoViet`. Gõ Việt không lưu lịch sử gõ. Bản nháp ở trong RAM.
- Task Scheduler chạy Gõ Việt ở khay khi đăng nhập bằng tài khoản hiện tại. Tác vụ GoViet.Input theo mã tài khoản chạy quyền thường, không đặt độ trễ, không lưu mật khẩu. Nếu chọn quyền quản trị, Windows vẫn hỏi UAC. Chỉ bỏ mục Run cũ sau khi xác minh tác vụ mới. Khi mở EXE từ nơi mới, Gõ Việt tự sửa đường dẫn của tác vụ khởi động đang bật nếu tệp cũ đã mất và ổ cũ còn truy cập được. Cài đặt chỉ hiện **Portable cùng Windows** khi chưa cài bộ gõ, hoặc **Mở ở khay khi đăng nhập** khi đã cài. Bỏ chọn để tắt.
- Bảng gõ tắt tự lưu. Nhập hoặc xuất TXT UTF-8 theo [tệp mẫu](dist/Go-tat-mau.txt).

**Sao lưu tất cả** tạo một tệp .gvbackup nén, không mã hóa. Tệp chứa tùy chọn nhập liệu, V/E, Telex/VNI, giao diện, phím tắt và bảng gõ tắt. Không kèm EXE, DLL, tài liệu, đường dẫn, bản nháp, clipboard hay trạng thái cài bộ gõ. Bản 1.7.4 đọc được tệp .gvbackup của 1.7.3 và chỉ khôi phục các mục còn hỗ trợ. Tệp mới cần Gõ Việt 1.7.4 trở lên. Chỉ lưu tệp ở nơi riêng tư.

Trên máy mới, mở Gõ Việt → Cài đặt → Dữ liệu và phiên bản → Khôi phục, chọn tệp .gvbackup và xác nhận. Chỉ định dạng này được hỗ trợ. Bạn sẽ được hỏi riêng về quyền quản trị, khởi động cùng Windows, Portable và tự động cập nhật. Chọn Hủy ở bước thứ hai để giữ các mục đó trên máy này. Ứng dụng bỏ qua mục không tương thích. Portable áp dụng ngay. Khi đổi quyền, Gõ Việt tự mở lại và giữ bản nháp. Windows có thể yêu cầu xác nhận.

**Sao lưu tự động** mặc định tắt. Bật trong Dữ liệu và phiên bản, chọn nơi lưu và tên tệp. Gõ Việt ghi ngay một bản, rồi ghi đè đúng tệp đó sau khi lưu thay đổi và trước khi ứng dụng tự thay EXE. Không lưu lịch sử. Nếu không ghi được, ứng dụng vẫn cập nhật và cảnh báo khi mở lại. Gõ Việt tự thử lại sau khi ổ kết nối lại, máy thức dậy hoặc ứng dụng mở lại. Khi đọc được số sê-ri ổ đĩa, Gõ Việt ghi nhớ trên máy để tránh ghi nhầm ổ khác dùng cùng ký tự. Để giữ thêm một bản riêng, sao lưu thủ công với tên khác.

Tắt rồi bật lại để đổi nơi lưu. Tắt vẫn giữ tệp và nhớ đường dẫn trên tài khoản này. Xóa thiết lập sẽ tắt sao lưu tự động và quên đường dẫn, giữ nguyên tệp. Trên máy mới cần bật lại nếu muốn dùng.

Khi lưu .gvbackup hoặc xuất TXT lần đầu, hộp lưu mở thư mục chứa `GoViet.exe`. Mỗi loại tệp ghi nhớ riêng thư mục lưu thành công gần nhất. Nếu thư mục đó không còn truy cập được, ứng dụng quay lại thư mục chứa EXE. Nhập TXT và Khôi phục mở thư mục tương ứng. Nếu đang bật sao lưu tự động, Khôi phục ưu tiên thư mục đó. Xuất TXT nhớ cả tên tệp đã lưu. `LastBackupFolder`, `LastExportFolder` và `LastExportName` chỉ lưu trong `HKCU\Software\GoViet` và được xóa khi chọn **Xóa thiết lập**.

## Cập nhật

Từ 1.6.0, Cài đặt → Dữ liệu và phiên bản → Tự động cập nhật mặc định bật. Từ 1.6.5, Gõ Việt kiểm tra bản ổn định trên GitHub mỗi 24 giờ, kể cả ở khay hoặc khi chạy quyền quản trị. Tắt tùy chọn này để chỉ kiểm tra bằng nút Cập nhật. Bản sao lưu có lựa chọn tự động cập nhật. Thời điểm kiểm tra chỉ lưu trên máy.

Khi chạy quyền quản trị, bấm Cập nhật như bình thường. Sau khi tải, Gõ Việt tự chuyển sang quyền thường để xác minh lại và thay tệp trong thư mục bạn có quyền ghi. Cần có Explorer đang chạy cùng tài khoản. Sau khi bản mới khởi động, Windows hỏi UAC để trở lại quyền quản trị. Chọn Không để tiếp tục với quyền thường. Lựa chọn quản trị cho lần mở sau vẫn được giữ.

Gõ Việt tải GoViet.exe, kiểm tra kích thước, phiên bản và SHA-256 do GitHub công bố. Khi bạn xác nhận cập nhật, ứng dụng thay EXE ngay sau khi tải và xác minh xong. Nếu bản mới đã tải sẵn, bấm Cập nhật ngay để chuyển bản. Chỉ cập nhật nền mới đợi 10 giây không dùng chuột và bàn phím. Hãy đóng hộp thoại và hoàn tất các hàng gõ tắt còn dở. Bản nháp và vùng chọn trong Gõ thử được chuyển trực tiếp giữa hai tiến trình trên máy. Lịch sử hoàn tác và từ đang gõ dở trong ứng dụng khác không được chuyển. Gõ Việt giữ trạng thái Portable và cửa sổ hoặc khay. Không gửi văn bản hay thiết lập lên GitHub.

Thư mục phải cho phép ghi và đổi tên. Gõ Việt xóa bản cũ sau khi chuyển thành công. Nếu bản mới không mở được, ứng dụng thử khôi phục EXE cũ. Dùng nút Cập nhật để kiểm tra thủ công nếu cập nhật nền không thành công. Tệp chưa ký số. Khi nâng từ 1.5.3, hãy lưu bản nháp, thoát từ khay và mở lại một lần.

Gõ Việt kiểm tra đăng ký và mã SHA-256 của hai DLL trước khi thay. Ứng dụng đang mở có thể dùng bản cũ đến khi mở lại. Nếu Windows còn giữ tệp cũ, Gõ Việt hẹn dọn khi khởi động lại. Nếu tệp bị khóa khiến việc thay thế thất bại, Gõ Việt sẽ thử lại một lần khi đăng nhập. Hãy giữ nguyên vị trí GoViet.exe.

## English

Right-click the tray icon or open **Settings → Typing**, then enable **Joined words** to keep tones when stretching vowels. Try `haifiiiii` (Telex) or `hai2iiiii` (VNI) for **hàiiiiii**. In Telex, type a, e or o once after a tone for a circumflex, then repeat it to stretch the vowel instead. Try bese → bế, besee → béee, mofo → mồ and mofoo → mòoo. The spellings bees and moof still work. Common English words such as windows, release and keyboard are recognized locally. Press Esc before Space to recover the original keys if needed.

Gõ Việt remembers your last manual Portable choice when reopened. Updates preserve the current session independently of sign-in settings. Stopping Portable during a session does not disable Start Portable at sign-in.

For compatible elevated windows, choose Settings → System → Administrator → Apply now. Approve the Windows prompt to switch immediately. Cancelling while enabling keeps the existing session. Uncheck to restart with standard privileges. Drafts and Portable mode transfer directly in memory between instances of the same account. Undo history does not transfer. Complete unfinished text expansions first.

This option is off by default. When enabled, Windows asks again at subsequent launches, including sign-in. Choose No at startup to run with standard privileges. Restoring Portable and elevation preferences requires separate confirmation. The secure UAC desktop is unsupported.

In Windows Search, use ENG (US) and check the V icon. Some fields accept keystrokes before Windows reports keyboard focus. Portable rechecks in the background. Keys typed before the field is identified are left unchanged.

Download the ZIP from [Releases](https://github.com/btanh258/GoViet/releases/latest), extract it to a permanent folder and open `GoViet.exe`. In **Cài đặt**, select **English** from the globe menu. The next button offers **Light**, **Dark** and **System**. For portable Vietnamese input, use the Windows ENG (US) keyboard, select Vietnamese in Gõ Việt, and click **Start Portable**. Press **Alt + Z** to switch input modes. The optional installed input method supports editing earlier words in compatible apps. Read the [English guide](dist/Guide-English.txt) for details.

## Cấu trúc

- `telex` xử lý từng phím, dấu, chữ hoa, dấu lặp, Backspace và Esc. Mỗi lần chỉ giữ một từ với tối đa 32 ký tự.
- `ime` là thư viện COM của Windows Text Services Framework. Hỗ trợ ứng dụng x86 và x64. Xử lý trong vùng soạn thảo do ứng dụng cung cấp, bỏ qua trường được báo là mật khẩu, PIN hoặc riêng tư.
- `app` dùng Win32, khay hệ thống và trình cài đặt. Cả hai DLL được nhúng vào tệp chạy. Trình cài đặt đặt chúng vào thư mục GoViet trong Program Files, đăng ký COM và hồ sơ bàn phím tiếng Việt qua TSF. Bước kích hoạt cho tài khoản hiện tại dùng InstallLayoutOrTip và SetDefaultLayoutOrTip sau khi bạn xác nhận.

## Dữ liệu ngôn ngữ

Bộ nhận diện có 6.467 mục khác nhau. Trong đó 3.111 mục bổ sung ở [supplement.txt](telex/src/supplement.txt) giúp nhận diện cách viết, không tham gia xếp hạng tần suất. Danh sách bổ sung được tách, chuẩn hóa và lọc từ Wiktionary tiếng Việt qua [Nối từ tiếng Việt](https://github.com/banhmi-collab/noi-tu-tieng-viet), chia sẻ theo [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/). Xem nguồn và phiên bản dữ liệu trong [Nguồn dữ liệu](dist/Nguon-du-lieu.txt) và cách tạo lại bằng Rust trong [tools/lexicon.rs](tools/lexicon.rs).

Mô hình thống kê trong `telex/src/lex.bin` và `context.bin` dùng 3.356 mục từ, 15.134 cụm hai từ và 6.850 cụm ba từ. Xếp hạng dựa trên tần suất và tối đa hai từ trước đó. Các quy tắc trong `smart.rs` xử lý lỗi thường gặp, đảo phím và một số trường hợp nhập nhằng. Mô hình nền không huấn luyện lại từ nội dung người dùng. Không bảo đảm khôi phục đúng mọi câu thiếu dấu.

Dữ liệu tổng hợp từ [Tatoeba](https://tatoeba.org/en/downloads) theo [CC BY 2.0 FR](https://creativecommons.org/licenses/by/2.0/fr/) và mẫu hội thoại riêng trong `tools/conversation.txt`. [Danh sách tác giả và nguồn](dist/Nguon-du-lieu.txt) cần được gửi kèm bản chạy. Đã có sẵn các tệp mô hình để biên dịch offline.

Để tạo lại mô hình, giải nén tệp TSV có thông tin tác giả ghi trong tệp nguồn, chuẩn hóa Unicode NFC và lưu ở `target/vie.tsv`. Từ thư mục dự án, chạy `rustc --edition=2021 -O tools/train.rs -o target/train.exe` và `target/train.exe target/vie.tsv`. Bản xuất tuần 26/12/2026 có SHA-256 `FE7BAA395AAC3C5930E5D8AFA7F05790E6E647AF3EDC2ACC84E75EC3B49E6563` trước khi giải nén. Dữ liệu xuất tuần khác có thể cho kết quả khác.

## Biên dịch trên Windows x64

Cần Rust stable MSVC, Visual Studio Build Tools có C++ Build Tools, Windows SDK và trình liên kết MSVC. Dùng thư mục target mặc định. Biên dịch hai DLL trước. Khi build EXE, Cargo nén riêng từng DLL và lưu mã SHA-256 để kiểm tra lúc cài đặt. Portable dùng trực tiếp bộ gõ và từ điển, không giải nén DLL.

```powershell
rustup target add i686-pc-windows-msvc x86_64-pc-windows-msvc
cargo build --locked -p goviet_ime --release --target i686-pc-windows-msvc --target x86_64-pc-windows-msvc
cargo test --locked --workspace -- --test-threads=1
cargo test --locked -p telex -p goviet_ime --target i686-pc-windows-msvc
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo build --locked --release -p goviet
cargo run --locked --release -p telex --example bench
```

Tệp chạy ở `target/release/goviet.exe`. Khi cần thay bộ gõ Windows đã cài, xem hướng dẫn cập nhật ở trên. Không cần cài Rust trên máy chỉ dùng bộ gõ.

## Phạm vi kiểm tra

Các bộ kiểm thử bao gồm đặt và sửa dấu Telex, gõ xen tiếng Anh, di chuyển con trỏ, xóa qua khoảng trắng, chọn tất cả và gõ đè trong ô thử, tạo đối tượng COM, kiến trúc và hàm xuất của hai DLL. Kiểm thử TSF trên x86 và x64 dùng tài liệu tạm, gọi bộ xử lý phím trực tiếp và không đăng ký bộ gõ vào Windows. Kiểm thử đọc trực tiếp chú thích từ Windows và kiểm tra đổi phím, phát hiện xung đột, giữ bản nháp khi chuyển trang. Ảnh giao diện thử được ghi ở target/preview.bmp, target/help.bmp và target/keys.bmp.

## Bổ sung tính năng

Khai báo mô tả ngắn, hướng dẫn, ví dụ và mã nút trong `app/src/guide.rs`. Dùng mô tả ngắn cho chú thích và thêm điều khiển vào `panels::ids` để được kiểm tra. Cập nhật nội dung phím bằng chỉ số từ `shortcuts.rs`. Mỗi thay đổi cấu trúc phím phải giữ được thiết lập cũ hoặc có bước chuyển đổi cấu hình. Kiểm tra ba trang sau khi biên dịch và cập nhật hướng dẫn bản phát hành.

Logo được dựng bằng Rust. Chạy `cargo run --locked --manifest-path tools/icon/Cargo.toml --target-dir target/icon-build` ở thư mục dự án nếu cần dựng lại. Thư viện PNG chỉ nằm trong công cụ tạo tài nguyên.

Phạm vi đọc ngữ cảnh tối đa là 64 đơn vị UTF-16 trước và 32 sau con trỏ. Đầu vào là chữ tiếng Việt dạng dựng sẵn. Ứng dụng cần hỗ trợ đọc và sửa vùng văn bản qua TSF để đổi dấu từ cũ. Nếu có vùng chọn, bộ gõ giữ hành vi gõ đè thông thường.

Cần kiểm tra thủ công sau khi cài bằng quyền quản trị trên Windows 11. Chuyển bằng Win + Space, thử chữ hoa, gõ nhanh, cách từ, đổi cửa sổ, di chuyển con trỏ, dán văn bản, phím tắt, Backspace, Esc, chọn ENG và gỡ bộ gõ. Thử riêng trên Notepad, Word, trình duyệt và ứng dụng chat. Chưa xác nhận tính tương thích từng ứng dụng hoặc luồng cài và gỡ trên máy thật.

## Hiệu năng

Đo bằng bản release. Bài đo lõi chỉ tính thời gian tạo từ và cập nhật chữ trong Rust. Độ trễ thực tế còn phụ thuộc TSF, ứng dụng nhận phím và việc vẽ chữ. Khi thu vào khay, ứng dụng chờ thông điệp Windows. Nếu bật Portable, luồng xử lý phím kiểm tra độ trễ mỗi giây để phát hiện lúc cần khôi phục.

## Tài liệu nền tảng

- [Yêu cầu với bộ gõ Windows](https://learn.microsoft.com/en-us/windows/apps/develop/input/input-method-editor-requirements)
- [Đăng ký hồ sơ TSF](https://learn.microsoft.com/en-us/windows/win32/api/msctf/nf-msctf-itfinputprocessorprofilemgr-registerprofile)
- [Bật bàn phím cho người dùng](https://learn.microsoft.com/en-us/windows/win32/tsf/installlayoutortip)
