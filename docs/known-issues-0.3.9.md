# tKey 0.3.9 và 0.3.10 · Lỗi đã biết và việc chưa kiểm tra

[Bàn giao R9](e10-r9.md) · [Bàn giao R8](e10-r8.md) · [Bàn giao R7](e10-r7.md) · [Bàn giao R6](e10-r6.md) · [Kết quả macOS R6](e10-r6-macos-results.md) · [Kết quả macOS R7](e10-r7-macos-results.md) · [Kết quả Windows R6](e10-r6-windows-results.md) · [Kết quả Windows R7](e10-r7-windows-results.md) · [Lịch sử kiểm thử](e10-history.md) · [Hướng dẫn cho lập trình viên](DEVELOPMENT.md)

Tài liệu này ghi các hiện tượng người dùng đã nêu khi thử bản 0.3.9 trên macOS mà **chưa được giải quyết**, cùng những việc chưa kiểm tra. Môi trường thử: macOS 15.7.7, Apple M1 Pro, bàn phím vật lý, tKey dựng cục bộ (ad-hoc). Mỗi mục ghi rõ bản đã thử. Không suy rộng sang bản, ứng dụng hay môi trường khác.

## Trạng thái ở 0.3.10

Các mục chưa giải quyết của 0.3.9 vẫn còn ở 0.3.10. Mã gõ chữ riêng của macOS không đổi. Bản 0.3.10 thêm:

- **Cả hai hệ điều hành:** kiểm tra cập nhật khi mất mạng không còn bị tính là đã kiểm tra trong ngày. tKey thử lại sau tối đa 30 phút.
- **Windows:** tự nhận ra game và gõ được qua Remote Desktop toàn màn hình, xem [nhận diện theo khả năng](capability-detection.md).

Đã kiểm trên macOS 15.7.7, Apple M1 Pro, tại `2b0c55e`: test lõi 113/113, test trang web và test giao diện đạt, 9/9 tình huống cập nhật giả lập đạt. Chưa gõ thật lại trong ứng dụng với bản này.

**Chưa kiểm tra ở 0.3.10:** Liên Minh Huyền Thoại thật và năm game đặt sẵn khác trên Windows, Remote Desktop thật sau lần sửa cuối, gói Windows x86 và ARM64 trên máy thật, máy Mac Intel, macOS 26. Khi gặp một chương trình chiếm bàn phím lần đầu, một đến hai giây gõ đầu chưa có dấu.

## Trạng thái khi phát hành 0.3.9

Bản 0.3.9 dựng từ main sau `31fd0c9` (có thêm bản sửa PowerPoint trên macOS), không phải R9 hay bản nháp `4001ecc`. Những mục ghi "đã sửa" bên dưới có trong bản này. Kết quả kiểm thử: [macOS](e10-r9-macos-results.md#14-kiểm-thử-main-31fd0c9-trước-khi-phát-hành-039) và [Windows](capability-detection.md). Các phần theo từng đợt R6 đến R9 được giữ làm lịch sử.

Còn hỏng rõ nhất: hộp chữ vẽ trong Excel trên macOS (mục 15), và ô tự điền sẵn phần gợi ý trên Windows khi tắt tuỳ chọn **Ô tự điền gợi ý**.

## Trạng thái sau R9 trên Cloud

Ba ca tái hiện trong [lượt tự rà soát R9](e10-r9.md) đã đạt dưới Wine và mô hình Swift. Chưa xác nhận hết lỗi ở Teams trên macOS. Ứng dụng tự thay chữ trong lệnh ghi AX vẫn có thể cho `viã`. Cần đối chiếu thêm thời gian xử lý trên máy thật khi kiểm tra lại vùng chọn.

## Trạng thái sau R8 trên Cloud

Đã có báo cáo [Windows R7](e10-r7-windows-results.md) và [macOS R7](e10-r7-macos-results.md). Mã [R8](e10-r8.md) xử lý tiêu điểm, vùng chọn, gợi ý và thời gian chờ theo từng loại ô. Các mục 1, 3–13 cần đối chiếu trên máy thật. Mục 2 là quy ước của lõi. R8 chưa phát hành.

Khi đọc báo cáo Mac, dùng 60/80 mẫu đầu Firefox, đối chiếu lại số 16/20 phiên thành công vì các mẫu và phiên chưa khớp. Giữ ca mất x ở hai ô giống nhau ở trạng thái mở. Tách số lỗi RapidInput theo từng nhịp, kể cả lượt 8/24. Số phiên Chrome lỗi cả ba lần gõ tăng từ 5/20 lên 8/20, chưa đủ dữ liệu kết luận về hồi quy.

## Đối chiếu trên mã nguồn R6

- Với Telex, lõi cho `haf noi → hà noi` và `haf nooij → hà nội`. Khi thử ô gợi ý, tách riêng từ đầu tiên.
- [Lõi](../core/engine.rs) chủ động giữ dấu khi mở lại từ bằng Backspace rồi gõ cùng phím dấu. [Kiểm thử](../tests/typing.rs) đã yêu cầu hành vi này. `baoss` hoặc `baos`, Space, Backspace, `ss` cho `baos`. Thay đổi quy ước này cần cân nhắc riêng.
- `awsd`, Backspace, `s` cho `ăs`. Bỏ a đầu tiên thì được `ưs`. Chưa xác định nguyên nhân trên thiết bị.

## Chưa giải quyết

### 1. Ô "Ga đi" trên trang bán vé tàu trong Edge mất dấu ở từ đầu tiên

- **Cập nhật 2026-12-22.** Bản sau 6eaa24b ra `h nội` thay vì `haf nội`. Đã tìm ra nguyên nhân mất `à` và sửa: xem mục 8 trong [nhận diện theo khả năng](capability-detection.md). Trên trang thật trong Chrome và Edge, `haf nooij` ra `hà nội` (phím gửi ở tầng bàn phím).
- **Hiện tượng.** Trong Edge, ô "Ga đi" của một trang bán vé tàu (ô `input` AngularJS có gợi ý `typeahead`, `autocomplete="off"`, đang mở DevTools): gõ `haf noi` ra `haf nội`. Từ đầu tiên không có dấu, từ sau có dấu.
- **Phạm vi đã thử.** Cùng chuỗi gõ trong một ô khác (ô tìm kiếm Google) ra `hà` đúng. Lỗi giống nhau ở bản 0.3.8, `8a115ea` và `58399fd` kèm bản sửa ChatGPT. Vì vậy **không phải hồi quy** của nhánh 0.3.9. Chưa thử Chrome, Safari hay Firefox trên cùng trang.
- **Dấu vết đã thu.** Với Edge, đường sửa chữ là gửi phím (không dùng Trợ năng): bộ gõ trả kết quả đúng, `stillFocused` đạt, rồi gửi chuỗi xoá và chèn, nhưng chữ hiện ra vẫn là phím gốc.
- **Nguyên nhân.** Chưa xác định. Chưa đối chiếu với cách trang xử lý sự kiện phím và thay đổi giá trị của ô.
- **Cách tái hiện.** Mở trang, nhấp vào ô, gõ `haf noi` bằng bàn phím vật lý.
- **R7 trên macOS (f44cd6f), chưa fix, chưa kiểm được.** Trang thật chưa có. Với trang cục bộ có ô `AXTextField` và ô `AXComboBox` (`AXAutocompleteValue=list`, `AXHasPopup=1`), `haf`, `haf noi`, `haf nooij` đạt 10/10 ở cả Edge và Chrome, nên mô phỏng không tái hiện được lỗi. Với DevTools mở, phím rơi vào DevTools nên phép thử không đánh giá được. Chưa đo vai trò AX, nhánh xử lý, vùng chọn ở mốc 50/250 ms trên trang thật. Xem [kết quả macOS R7](e10-r7-macos-results.md).

### 2. Đã làm rõ ở R6 · Gõ `baos`, Space, Backspace rồi `s` ra `báo`, không phải `baos`

- **Hiện tượng.** Gõ `baos` rồi Space ra `báo `. Nhấn Backspace xoá khoảng trắng rồi gõ `s`: kết quả vẫn là `báo`. Người dùng mong đợi `baos`, tức là phím `s` huỷ dấu sắc của từ vừa mở lại.
- **Bản đã thử.** 0.3.8, trong ứng dụng ChatGPT. **Chưa thử** trong ứng dụng khác nên chưa biết lỗi riêng của ChatGPT hay chung.
- **Nguyên nhân.** Quy ước mở lại từ của lõi, xem phần đối chiếu R6.

### 3. Kết quả `ưs` trong phép thử Backspace nhanh

- **Hiện tượng.** Phép thử `ắ`, `d`, Backspace nhanh, `s` (bản có sửa Backspace gối đầu): cả 19 lần cho `ăs` hoặc `ưs`. Phần `ăs` là đúng. Kết quả `ưs` thuộc một vấn đề khác liên quan đến phím `w`, chưa được phân tích.
- **Nguyên nhân.** Chưa xác định.

### 4. Game Mode trên macOS chưa thử hết

- Gõ tiếng Việt trong khung chat đã thử với **Game Enter** trong League of Legends: gõ được.
- **Chưa thử** Game Auto và Game T trong game thật. Game Auto chỉ sửa khi tìm thấy ô nhập chữ, không sửa mù.
- **Chưa thử lại** Game Enter sau các sửa lỗi cuối cùng của 0.3.9.

### 5. Firefox: ô đầu tiên sau khi mở không nhận dấu

- **Hiện tượng.** Trong Firefox 162 mở mới, ô đầu tiên được gõ vào ra chữ thô (`vaxng`, `usser`, `haf nooij`) cả 5 ca đầu rồi các ô sau đạt. Lặp lại với ô đầu là textarea, input và contenteditable đều như vậy.
- **Bản đã thử.** 7be9965 và 4001ecc, cùng kết quả, nên **không phải hồi quy** của R6. Chrome không bị.
- **Phạm vi.** Phím giả từ hệ điều hành, hồ sơ Firefox tạm do driver dựng. Chưa thử bằng tay.
- **Nguyên nhân.** Chưa xác định. Có thể tKey phản ứng chậm lúc tiếp xúc đầu với Firefox, hoặc do hồ sơ tạm.
- **R7 trên macOS (f44cd6f), cải thiện nhưng chưa hết.** Ô đầu mở mới từ 0/80 lên 60/80. Trong 20 lần mở, 4 lần vẫn lỗi cả ô đầu lẫn lần lặp lại ô đầu rồi tự hết khi sang ô khác. Cả bốn ca đầu đều 15/20. Kiểu lỗi vẫn là chữ thô, không mất ký tự. Chưa biết vì sao 4 lần đó lỗi.
- **Firefox 162.0.2 làm lỗi nặng hơn trên bản 0.3.9.** Từ bản này, lệnh ghi `AXSelectedText` chèn chữ mà không thay vùng chọn: `haf` ra `hàa`, các chữ sau lẫn vào nhau ở mọi ô, không chỉ ô đầu. Lặp lại được khi không chạy tKey. Các kết quả đạt trước đó đo trên 162.0.1. **Đã sửa trong 0.3.9** bằng cách gửi phím cho mọi nội dung web, xem [nhận diện theo khả năng](capability-detection.md).

### 6. Chrome và Firefox: thỉnh thoảng mất dấu ở từ đầu câu

- **Hiện tượng.** Câu dài gõ vào ô trống, từ đầu giữ chữ thô (`cacs`), phần còn lại đúng.
- **Phạm vi.** Cả hai bản, xuất hiện ngẫu nhiên. Cùng kiểu với ô "Ga đi" ở mục 1. **Nguyên nhân** chưa xác định.
- **R7 trên macOS.** Trong phép thử có xoá ô bằng phím, ca này không còn gặp ở Chrome đã chạy sẵn (40/40) và Edge (10/10). Ở bản dựng R6 chưa xoá ô bằng phím, một số lần mất dấu ở từ đầu là do phép thử, nên chưa tách được lỗi thật. Chưa kết luận hết.

### 7. Gõ cực nhanh (≤ 5 ms giữa hai phím) hỏng ở mọi trình duyệt

- **Hiện tượng.** Khoảng 200 phím mỗi giây trở lên cho `úser`, `ăss`, `dowưwwwww`. Ở 2 ms hỏng ở cả sáu loại ô của `RapidInput`. Ở 12 ms đạt mọi ca.
- **Phạm vi.** Cả hai bản. Tốc độ này người thật không đạt, chưa rõ giới hạn thật. Xem [kết quả R6 trên macOS](e10-r6-macos-results.md).
- **R7 trên macOS.** Không đổi. `RapidInput` 4 lượt: 6, 6, 6, 8 ca hỏng trên 24 (R6: 7, 8, 8), đều ở nhịp 2 ms và 0 đến 2 ca ở 5 ms. Phép thử Chrome: `vaxng`, `vax123456789`, `usser` ở 12 ms chỉ đạt 3 đến 5/5, ở 5 ms đạt 0 đến 1/5, ở 2 ms đạt 0/5. Ca ra chữ thô hoặc bị cắt (`va`, `us`, `ú`), không thấy nhân đôi.

### 8. Chrome mở mới: có phiên không bao giờ đổi dấu (phát hiện ở R7)

- **Hiện tượng.** Khoảng một phần ba số phiên Chrome 159 mở mới (hồ sơ tạm) giữ chữ thô ở mọi ô cho đến khi thoát Chrome: `vaxng` vẫn là `vaxng`. Chờ 6 giây, đổi ô, mở tab mới đều không cứu được. CPU của tKey bình thường (0,4%).
- **Số đo.** 20 phiên mỗi bản, phím giả cách 40 ms. Lỗi cả ba lần gõ (ô đầu, lặp lại, ô thứ hai): R6 5/20, R7 8/20. Lỗi riêng lần đầu rồi tự hết: R6 8/20, R7 1/20. Ô đầu đạt: R6 7/20, R7 11/20. Chrome đã chạy sẵn: 40/40.
- **Phạm vi.** Có ở **cả R6 và R7**, nên **không phải hồi quy**. Cỡ mẫu nhỏ, chưa phân biệt được R7 tốt hay xấu hơn R6 ở tỉ lệ lỗi cả phiên. Bộ 10 phiên đầu cho số khác (R6 37/40, R7 27/40) và đã loại khỏi kết luận.
- **Quan sát.** Trong phiên đang lỗi, sau khi một tiến trình khác đọc `AXFocusedUIElement` của Chrome thì lần gõ sau đạt. **Giả thuyết chưa chứng minh:** cây trợ năng của Chrome chưa bật ở lần liên hệ đầu, lần dò ngắn (50 ms) của tKey không đủ để đánh thức nó và phiên giữ nguyên trạng thái đó.
- **Chưa làm.** Chưa đọc cờ AX của Chrome ngay lúc phiên đang lỗi, chưa thử với hồ sơ thường của người dùng, chưa thử gõ tay. Chưa có bản sửa.

### 9. Hai ô cùng nội dung: ký tự `x` bị mất

- **Hiện tượng.** Ô 1 có `va`, JS đặt tiêu điểm sang ô 2 cũng có sẵn `va`, gõ `x`: ô 2 vẫn `va`, ký tự `x` mất (0/5).
- **Phạm vi.** Cả R6 và R7, như nhau. Có thể do phép thử (JS đặt giá trị và tiêu điểm nên bộ đệm từ của tKey còn từ cũ). Chưa phân tích, chưa chứng minh là lỗi của người dùng thật.

### 10. RAM của tKey R7 cao hơn R6

- RSS tối đa 65 MB so với 40 MB ở R6 trong cùng phép đo 150 mẫu. Footprint gần bằng nhau (30 MB so với 31 MB). Chưa phân tích nguyên nhân, chưa biết có ảnh hưởng người dùng không.

### 11. Windows: mất riêng hook bàn phím chỉ được gắn lại sau khoảng 15 giây (R7)

- **Hiện tượng.** Khi hook bàn phím biến mất mà hook chuột còn chạy, chữ có dấu ra thô cho đến nhịp watchdog thứ ba (khoảng 15 giây); các phím đã lọt không được phát lại.
- **Bản đã thử.** R7 gắn lại 4/4 mốc nhấn (+100, +470, +1.300, +4.970 ms), còn 7be9965 chỉ gắn lại ở mốc +100. Hook bị gỡ bằng bản thử riêng chứ Windows chưa tự tháo, nên chưa thử trường hợp thật. Xem [kết quả Windows R7](e10-r7-windows-results.md).

### 12. Windows: ô Edit chậm từ 50 ms trả chữ thô; câu dài khi con trỏ báo cũ (R7)

- **Hiện tượng.** Ô `EDIT` thật mà luồng giao diện bị chặn 50, 200 hoặc 2.000 ms mỗi ký tự cho chữ thô ở cả R7, 7be9965 và 4001ecc (đường lùi an toàn, không sửa nhầm). Khi ô báo con trỏ cũ mỗi phím, R7 sửa được `dduwowngf` và `awsd`, BS, `s`, nhưng câu dài vẫn hỏng ở các từ sau (cả ba bản).
- **Phạm vi.** Ô giả chặn toàn bộ luồng, khác ô chậm thật; hàng đợi phím hoãn của R6 chưa thử trên ô chậm thật.

### 13. Windows: gõ dồn 0 ms rơi về chữ thô (R6, R7, 4001ecc)

- **Hiện tượng.** Trong Notepad, `học` ra `hocj` và `Vieetj Nam` ra chữ thô trong phần lớn lượt khi phím cách nhau 0 ms; `dowwwwwwww` ra `dowưwưwưw`. Từ 3 ms trở lên đạt.
- **Phạm vi.** Cả ba bản, không phải hồi quy. Tốc độ này người thật không đạt.

### 14. Mất dấu khi tìm người sau @ trong ứng dụng Teams trên macOS

- Người dùng gặp lỗi khi đang gõ tên trước khi chọn người. Cùng thao tác trên Zalo vẫn gõ được. Chưa xác định bản tKey đã dùng.
- Lõi giữ đúng kết quả so với trường hợp không có tiền tố ở 240/240 phép so sánh. Mô hình R8 xử lý được tiêu điểm mất thoáng qua, vùng chọn tự thu và con trỏ chậm. Nếu chỉ thấy dòng gợi ý và không xác nhận được ô soạn, tKey giữ phím gốc.
- **Đã sửa trong 0.3.9.** Trợ năng chỉ vào dòng gợi ý trong khi phím vẫn vào ô soạn. tKey giữ từ và đối chiếu chữ trong ô soạn trước khi xoá. Đã thử trên Teams thật, xem [nhận diện theo khả năng](capability-detection.md).
- [Kiểm tra trên từng loại ô](e10-r8.md) trước khi kết luận. Phân biệt tên hiển thị trong ô, kết quả lọc và việc ứng dụng tự thay đổi nội dung sau khi nhận phím.

### 15. Hộp chữ vẽ trong Excel trên macOS không nhận tiếng Việt

- **Hiện tượng.** Trong hộp chữ vẽ trên trang tính, `haf nooij` giữ nguyên phím gốc. Không mất hay thừa chữ. Gõ thẳng vào ô bảng tính vẫn đúng.
- **Nguyên nhân.** Excel không báo tiêu điểm nào khi con trỏ ở trong hộp chữ, nên tKey không biết phím đi vào chữ hay vào hình đang chọn. Nếu nhầm, phím xoá của tKey có thể xoá mất hình.
- **Đã thử.** Bản sửa PowerPoint sau `31fd0c9`. Chưa thử hộp chữ trên bản 0.3.8.

## Không phải lỗi (đã giải thích)

- **`usserr` phụ thuộc tùy chọn.** Với Telex, Unicode, gõ tự do và kiểm tra chính tả bật, `usser` cho `user`, `usserr` cho `userr`. Tắt kiểm tra chính tả, hai kết quả lần lượt là `usẻ` và `user`. Tự khôi phục còn phụ thuộc việc lõi nhận diện từ. Trong mẫu kiểm tra R6, `user` rồi Space vẫn cho `ủe` kèm khoảng trắng khi bật Tự khôi phục.
- **`d` rồi Space ra `fddffddfsdfdf`.** Đó là quy tắc gõ tắt riêng của người dùng (`d` → `fddffddfsdfdf`) trong danh sách "Gõ tắt của bạn". Xoá quy tắc đó thì hết.

## Đã sửa trong lần phát hành này

| Hiện tượng | Cách xử lý |
|---|---|
| `dowwwwwwww` trong ô tìm kiếm Chromium ra `do` rồi nhiều `ư` | Trình duyệt Chromium dùng đường gửi phím như 0.3.7 thay vì ghi `AXSelectedText`. |
| Gõ tiếng Việt trong khung chat game không ra dấu | Game Enter và Game T sửa chữ không cần ô nhập, dựa vào trạng thái chat từ phím mở khung. |
| `ắ`, `d`, Backspace nhanh, `s` ra `ắăs` | tKey gửi cú nhả Backspace của chính nó trước khi xoá, vì hệ thống bỏ phím xoá khi phím thật còn đang giữ. |
| ChatGPT (`com.openai.codex`) mất dấu: `chaof` ra `chao` | ChatGPT báo đã đặt vùng chọn nhưng vùng chọn không đổi. tKey nhận ra điều đó khi chạy, nhớ ứng dụng không nhận ghi Trợ năng và dùng đường gửi phím như 0.3.8. Không cần thêm ứng dụng vào danh sách. |
| Mất chữ khi gõ chồng phím trên macOS: `haf` ra `h`, `s]ar` ra `sa` | tKey tự ghi nhớ phím đang giữ và không gửi chữ mới trên phím đó. |
| Mất dấu khi danh sách gợi ý mở: `@tên` trong Teams, ô Ga đi của dsvn.vn | Danh sách gợi ý chiếm tiêu điểm không còn làm mất từ đang gõ, trên cả hai hệ điều hành. |
| PowerPoint trên macOS không ra dấu (0.3.8 cũng vậy) | tKey nhận ra ô chữ ẩn trên trang chiếu qua nơi nhận tiêu điểm, và không xoá gì khi đang chọn ảnh hay nhiều hình. |
| Windows: gõ qua AnyDesk ra `chao·ào`, từ đầu trong PowerPoint thừa chữ | Phím xoá mang mã vật lý như phím thật, ký tự tạm là một chữ cái. |
| Gói Windows không dựng được bằng Zig (`undefined symbol: ImmGetDefaultIMEWnd`) | Thêm `-limm32` vào lệnh liên kết trong `scripts/windows.py`. |

Cách tự nhận ra ứng dụng không nhận ghi Trợ năng nằm trong `RangeTrust` (`macos/Input.swift`). Nó bắt hai kiểu lỗi: lệnh đặt vùng chọn báo thành công nhưng vùng chọn không đổi, và lệnh ghi chữ báo thành công nhưng chữ không đổi ở lần xem lại thứ hai. Phần đã học chỉ nằm trong bộ nhớ của một lần chạy. Hai danh sách từng có trong bản nháp (mã trình duyệt Chromium và `requiresRangeEdit`) đã được bỏ, xem [nhận diện theo khả năng](capability-detection.md).

## Chưa kiểm tra

- **macOS 26 (Liquid Glass).** Máy thử là 15.7.
- **Trình duyệt và ô nhập:** Chrome và Firefox mới thử bằng phím giả (xem [kết quả R6](e10-r6-macos-results.md)), chưa thử bằng tay. Chưa thử Safari và ô mật khẩu.
- **Bảng mã và kiểu gõ:** TCVN3, VNI Windows, VIQR khi gõ thật.
- **Các gói Windows** (x64, x86, arm64) được dựng chéo bằng Zig trên Mac và chưa chạy trên Windows thật trong lần này. Bản dựng bằng MSVC từ `main` đã thử trên Windows 10 thật, xem [kết quả Windows R6](e10-r6-windows-results.md); gói x86 và arm64 vẫn chưa chạy.
- **Cơ chế tự nhận ra ứng dụng không nhận ghi Trợ năng** chỉ thử bằng ChatGPT. Kiểu lỗi thứ hai (ghi chữ không đổi) chỉ có kiểm thử cho điều kiện, chưa thử trên ứng dụng thật. Đã thử thêm Teams và Zalo, xem [nhận diện theo khả năng](capability-detection.md).
- **R7 trên macOS:** Telegram, ChatGPT, Game Enter, Game T, Game Auto; thanh địa chỉ và hồ sơ trình duyệt thường; thời gian callback, thời gian chờ AX và số lần hết hạn trong tKey (bản dựng không xuất số này); `baos`, Space, Backspace, `s` riêng; nhấp chuột dời con trỏ; gõ tay thật. Xem [kết quả macOS R7](e10-r7-macos-results.md).
- **`dowwwwwwww` trong ô tìm kiếm Google của Chromium** trên bản phát hành: chưa có xác nhận bằng tay trong phiên này.
