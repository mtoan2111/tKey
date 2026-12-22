# E10 R9 — kết quả kiểm thử macOS trên máy thật

Báo cáo này chỉ nói về macOS. Kết quả Windows nằm ở `docs/e10-r9-windows-results.md` do phiên Windows viết.

Mọi số liệu dưới đây đo trên một máy, bằng phím **tổng hợp** (CGEvent do công cụ thử tự phát, không phải phím vật lý). Chỗ nào chưa chạy thì ghi BLOCKED hoặc "chưa chạy". Không ghi PASS cho ca chưa thử.

> **Cập nhật 2026-12-22:** không phát hành bản R9 này. Xem [mục 13](#13-kết-luận-go--no-go-cho-039).

## 1. Commit và môi trường

| Mục | Giá trị |
|---|---|
| Commit kiểm thử | `82ac991` (merge PR #44, gồm `36bafa1` mã R9 và `82d56b0` tài liệu). Bản R8 so sánh: `f49cb09` |
| Cách dựng | `python3 scripts/macos.py` từ nguồn sạch, ký ad-hoc, mỗi bản một worktree riêng. Chỉ một tKey chạy tại một thời điểm |
| Máy | Mac M1 Pro, macOS 15.7.7 (Darwin 24.6.0), arm64 |
| Ứng dụng | Chrome 159.0.8154.113, Edge 159.0.4402.72, Firefox 162.0.1, Safari 26.5, Teams 26304.1206.5384.1209, Telegram 7.5.3, Zalo 26.12.10, TextEdit 1.20 |
| Cách gõ | `typer3` tự viết (CGEvent, phím tổng hợp). Selenium chỉ đọc giá trị ô, không `send_keys` |
| Cách đọc kết quả | AX (`axval`, `axbox`, `axchain`) hoặc `value` qua Selenium. Công cụ nằm ngoài repo, không commit |
| Cài đặt tKey | Tắt gõ tắt (`expand` = false) trong lúc thử. `literal` = false. Giá trị gốc `expand=1`, `literal=0` |

Hạn chế chung của cách thử: phím tổng hợp đi qua đúng event tap của tKey nhưng không có thời gian giữ phím và độ trễ của bàn phím thật. Ca đua thời gian (R9 mục 2, 3) có độ phủ giới hạn bởi jitter vài ms của bộ gõ thử.

## 2. Ứng dụng đã thử

| Ứng dụng / loại ô | Kết quả | Ghi chú |
|---|---|---|
| Chrome 159, `input`/`textarea`/`contenteditable`/combobox, trang thử 20 ô | Đã thử, đầy đủ | Mục 3 |
| Edge 159 | Đã thử, bàn phím thật qua Tab, 7 ca × 10 | 7/7 đạt |
| Firefox 162 (phiên Selenium sạch) | Đã thử | R9 lỗi 5/7 ca, R8 đạt (B-02). **Cập nhật:** Firefox thường (không tự động hoá), 7 phiên × 7 ca: R9 49/49, R8 49/49 |
| Safari 26.5 | Đã thử một phần | Đạt, trừ tự viết hoa của Safari và hai lần Tab rơi vào ô mật khẩu |
| TextEdit, tài liệu mới | Đã thử | 9 ca × 20 lần: 180/180 |
| Telegram, ô soạn trong *Saved Messages* | Đã thử | 9 ca × 20 lần: 180/180 |
| Zalo, ô **tìm kiếm** | Đã thử | Lỗi từ đầu tiên, có cả ở R8 (B-03) |
| Microsoft Teams, ô soạn trong chat với chính người dùng | Đã thử | `Haf` đạt, sau `@` lỗi (B-01) |
| NSTextField, NSTextView | Qua TextEdit, Telegram (Qt) và ô tìm kiếm Zalo. Chưa có ô NSTextField thuần | Một phần |
| WebView | Teams (WKWebView), Zalo, trang thử | Đã thử |
| Spotlight | **BLOCKED** | Phím tắt tổng hợp không mở được Spotlight trên máy này. Không đổi phím tắt của người dùng |
| Notes | **Không thử** | Tạo ghi chú thử sẽ chạm dữ liệu iCloud của người dùng |
| ChatGPT (`com.openai.codex`) | **Không thử** | Cửa sổ đang là luồng làm việc thật, có thể có bản nháp. Cmd+A, Backspace sẽ xoá bản nháp |
| VS Code / Electron | **BLOCKED** | Computer Use chỉ cho nhóm IDE bấm chuột, không cho gõ. Không dùng công cụ khác để vượt giới hạn |
| Game Mode | **BLOCKED** | Không có game để vào, không đo được |

Ô thuộc loại chưa có trong báo cáo cũ: Telegram (Qt), Zalo (ô tìm kiếm Electron), Teams (ô soạn WKWebView có danh sách `@`), Safari và Firefox qua bàn phím, ô `contenteditable` chứa emoji lớn.

Không gửi tin thật. Teams và Telegram chỉ dùng chat với chính người dùng. Zalo chỉ dùng ô tìm kiếm. Không gõ vào chat có người khác để tránh báo "đang soạn tin". Không phát phím Return ở bất kỳ ca nào.

## 3. Bảng PASS / FAIL / BLOCKED

Số lần là số lượt thử. "Gap" là khoảng cách giữa hai phím.

| # | Hạng mục | Kết quả | Số liệu |
|---|---|---|---|
| 1 | `test.py --sanitize`, `cargo test --locked` (101), `web-test`, `preview` | PASS | rc=0 cả bốn |
| 2 | Nhận diện loại ô: 9 nhãn đề bài + ô thường, tự điền bật/tắt, ca S1–S5 | PASS | 3/3 mỗi ô (chưa đạt ≥ 20 lần) |
| 3 | Tắt "Tiếng Việt trên thanh địa chỉ" | PASS | Ô thường không đổi. Ô "Address and search bar" ra chữ thô như thiết kế |
| 4 | Đổi ô: JS, Tab, Shift+Tab, click, 8 chuỗi × 5 lần | PASS | Không có phím tràn sang ô khác |
| 5 | Đua click với phím, 5 chuỗi × 13 độ lệch (−24..+24 ms) × 5 lần = 325 lượt | PASS | Chỉ có ca lành tính (phím đã gõ trước khi đổi ô) |
| 6 | Tốc độ gõ ≥ 20 ms, 9 chuỗi × 2 kiểu nhả phím × 10 lần | PASS | 10/10 |
| 7 | Tốc độ gõ 12 ms | PASS có kèm sai sót | 0–2 lần hỏng trên 10, kết quả là chữ thô hoặc đổi dở |
| 8 | Tốc độ gõ ≤ 5 ms | FAIL (giới hạn) | Chủ yếu chữ thô, có ca đổi dở như `úser`, `đawng`. R8 cũng vậy |
| 9 | Dấu thanh sót kiểu `vaã`/`viã` | PASS (không thấy) | Không có đầu ra `viã` ở ca nào |
| 10 | Văn bản dài textarea thuần, mốc UTF-16 14…65536 | PASS | 19–20/20 ở 1.000, 65.535, 65.536 |
| 11 | Văn bản dài `contenteditable` chứa emoji | FAIL (an toàn) | ≥ 50.000 đơn vị: 3/5. ≥ 60.000: 0/5. Giữ chữ thô, không mất dữ liệu |
| 12 | NFD 65.535 trong textarea | Một phần | 1–2/3 chưa đổi. Tab Chrome sập ở 65.536 NFD, cả khi không có tKey |
| 13 | Teams, ô soạn, không có `@` (`Haf`, `haf nooij`, `vaxng`…) | PASS | 18–20/20, hai lần mất dấu cuối trên 40 từ (B-04) |
| 14 | Teams, sau `@`, danh sách gợi ý mở | **FAIL** | R9: `@Haf` 0/20, `@Nguyeexn` 1/20. R8: 0/8 (B-01) |
| 15 | Zalo, từ đầu tiên trong ô tìm kiếm trống | **FAIL** | 0/10 ở gap 40 và 20 ms, 10/10 ở ≥ 70 ms. R8 giống hệt (B-03) |
| 16 | Firefox phiên mới, ô đầu, gõ bàn phím | Selenium: **FAIL** (R9). Firefox thường: PASS | Selenium: R9 5/7 ca 0/10, hai lần chạy, R8 đạt. Firefox thường (hồ sơ tạm, không Marionette): R9 49/49, R8 49/49 (B-02) |
| 17 | Chrome, Edge bàn phím thật | PASS | 7/7 mỗi trình duyệt |
| 18 | Độ trễ, CPU, RAM | Xem mục 10 | |
| 19 | Dài hạn 10/30/60 phút R8 vs R9 | Một phần | R9 theo dõi hơn 4 giờ. R8 chỉ 24 phút |
| 20 | Gõ tắt, Undo/Redo, sleep/wake, khoá màn hình, ép thoát app, nâng cấp | **Chưa chạy** | Xem mục 7 phần "Chưa phủ" |
| 21 | Fuzz ngẫu nhiên có trạng thái, 100 lần cho ca chập chờn | **Chưa chạy** | |

## 4. R8 so với R9 (cùng máy)

| Hạng mục | R8 `f49cb09` | R9 `82ac991` |
|---|---|---|
| Ma trận nhãn ô, S1–S6 (Chrome, 10 ô × 3 lần) | 3/3 mọi ô | 3/3 mọi ô. Khác S6 (xem dưới) |
| S6: ô thường có `ng` được chọn, gõ `x` | `ABC vã` | `ABC vax` (theo thiết kế R9, ô không có tự điền thật) |
| Lỗi R8 theo tài liệu R9 (`AãC va`, `Aãva`) | **Không tái hiện** | — |
| Teams `@Haf`, `@Nguyeexn` (gap 40/100/200) | 0/8 ở mọi gap | 40 ms: 4/6 và 2/6. 70–200 ms: 0/6 |
| Zalo, từ đầu ô tìm kiếm | 0/10 ở 40 và 20 ms | 0/10 ở 40 và 20 ms |
| Firefox phiên mới | Đạt (`hà nội` 9/10, còn lại 10/10) | 5/7 ca 0/10 |
| Tốc độ gõ 12 ms | `vaxng` 10/10, `vax123456789` 10/10, `awsd<s` 7/10 | `vaxng` 8–9/10, `vax123456789` 9–10/10, `awsd<s` 8–9/10 |
| Tốc độ gõ 5 ms | Gần 0/10 | Gần 0/10 |
| TextEdit, Telegram (9 ca) | 10/10 mỗi ca | 20/20 mỗi ca |

Chú ý: mình không tái hiện được lỗi `AãC va` của R8 trên trang thử trong Chrome. Điều này có nghĩa là trên macOS, thay đổi nhận diện nhãn của R9 **chưa có bằng chứng sửa lỗi thực tế**. Có thể lỗi chỉ xảy ra ở thanh địa chỉ thật có tự điền thật, ô mình chưa đo được.

## 5. Lỗi cũ đã xác nhận được sửa hoặc không tái hiện

- Không có phím nào tràn sang ô khác khi đổi ô bằng chuột, Tab, JS (mục 3, hàng 4–5).
- Không thấy `viã`/`vaã` ở bất kỳ ca nào, kể cả gõ rất nhanh.
- Gõ trong ô có nhãn "địa chỉ", "URL", "Address" (ô thường) giữ đúng vùng sửa. Không xoá chữ ngoài vùng sửa.
- Dấu thanh đổi đúng ở các mốc UTF-16 14 đến 65.536 trong textarea thuần.
- Với Teams, `Haf` không có `@` đổi dấu đúng.

## 6. Lỗi cũ còn lại

- Firefox do Selenium điều khiển: ô đầu không đổi dấu ở R9 (xem B-02). Không tái hiện trên Firefox thường.
- Gõ ≤ 5 ms: chữ thô hoặc đổi dở. Đây là giới hạn đã biết, không phải thụt lùi.
- `contenteditable` rất lớn có nhiều emoji: không đổi dấu, giữ chữ thô.
- Teams sau `@` (B-01). Tài liệu R9 nói "chưa xác nhận chính Teams". Giờ đã xác nhận trên Teams thật: **chưa sửa**.
- Giới hạn R9 đã ghi: trang đổi `va` thành `vi` ngay trong lệnh ghi AX cuối cùng (không thử được bằng công cụ của mình).

## 7. Lỗi mới do người kiểm thử tìm ra

### B-01 · P1 · Teams: sau `@` không đổi dấu khi danh sách gợi ý đang mở

- **Điều kiện**: Teams desktop, ô soạn trong chat. Gõ `@` rồi gõ chữ. Danh sách "Suggestions" hiện lên.
- **Bước tái hiện**: mở chat với chính mình, nhấp ô soạn, gõ `@Haf` rồi `@Nguyeexn`, không gõ Return.
- **Mong đợi**: `@Hà`, `@Nguyễn`.
- **Thực tế**: `@Haf`, `@Nguyeexn`. R9 gap 40 ms: 0/20 và 1/20. Đo riêng ở 40 ms: `@Haf` 4/6 đổi được, `@Nguyeexn` 2/6. Gap 70, 100, 200 ms: 0 trong 6. R8: 0/8 ở mọi gap.
- **Tần suất**: gần như luôn ở tốc độ gõ thật. Chỉ đôi lúc đạt ở 40 ms vì phím đến trước khi danh sách chiếm tiêu điểm AX.
- **Bằng chứng**: `axchain` lúc danh sách mở: tiêu điểm là `AXStaticText` (value "Share someone's contact info") trong `AXList` tên "Suggestions", rồi lên `AXWebArea`. Chữ hiển thị trong ô soạn vẫn là chữ thô (`@Haf`), còn `Haf` không có `@` thì đổi dấu đúng. Giá trị AX của ô soạn khi trống là chuỗi giữ chỗ `Type a message\n`.
- **Nguyên nhân (đã xác nhận bằng mã)**: `macos/Input.swift:661` chỉ coi `AXRow`, `AXList`, `AXListBox`, `AXMenu`, `AXMenuItem`, `AXOption` là danh sách chọn. Teams báo `AXStaticText`. `editor()` lên cha (`AXList`, `follow: false`), không soạn được, trả `nil`. `updateFocus` thử lại một lần sau 2 ms (dòng 717–726) nhưng tiêu điểm AX vẫn nằm trong danh sách đến khi người dùng đóng nó. Vì vậy phím gốc đi qua.
- **Hướng sửa**: nhận danh sách theo cấu trúc (cha là `AXList` có tên "Suggestions" hoặc `AXPopUp`) chứ không theo vai trò của phần tử được chọn. Khi tiêu điểm nằm trong danh sách, dùng lại ô soạn đã xác minh trước khi danh sách mở, và chỉ chấp nhận nếu giá trị, vùng chọn của ô đó khớp với chữ tKey vừa phát.
- **Rủi ro hồi quy**: dùng nhầm ô cũ khi tiêu điểm thật đã chuyển. Cần kiểm tra danh tính và chữ trước cuối, như R9 làm với `verifyEnd`.
- **Loại**: lỗi tKey (chưa xử lý trường hợp), không phải giới hạn của hệ điều hành.

### B-02 · P3 (hạ từ P1, chỉ thấy khi Firefox do Selenium điều khiển) · Firefox phiên mới: ô đầu không đổi dấu ở R9

- **Điều kiện**: Firefox 162.0.1 do Selenium/Marionette khởi chạy, hồ sơ sạch, ô đầu của trang thử, gõ bằng bàn phím.
- **Thực tế R9**: `haf nooij`, `ABC vax`, `vaxng`, `@Haf`, `dduwowngf` đều 0/10 (chữ thô). Ca có phím mũi tên (`ABxC va`, `ABxva`) 10/10. Lặp lại hai lần trên R9 cho cùng kết quả.
- **R8**: cùng quy trình: `hà nội` 9/10 (một lần `haf nội`), `ABC vã`, `vãng`, `@Hà`, `đường` đều 10/10.
- **Bằng chứng AX**: tiêu điểm AX của phiên Firefox này là `AXWebArea` với `loc = -1` (không có vùng chọn), `value` rỗng. Ô nhập thật không được công bố.
- **Nguyên nhân (giả thuyết, chưa chứng minh)**: R9 mở rộng bước xác minh cuối cho **mọi** sự kiện xoá (`finalCheck = erase > 0`, dòng 1861; `stillFocused(... verifyEnd: true)`, dòng 1878–1879) và `sameTarget(afterWait: true)` (dòng 1408–1415) bỏ lối tắt `CFEqual(focus, raw)`, buộc gọi lại `editor(raw)`. Với tiêu điểm là `AXWebArea` không có vùng chọn, bước này không xác nhận được nên tKey huỷ chuyển đổi. Mình không sửa mã để thử giả thuyết.
- **Xác nhận trên Firefox thường (cập nhật)**: Firefox 162.0.1 khởi chạy trực tiếp, hồ sơ tạm mới mỗi phiên, không Selenium/Marionette, trang thử `page4.html` (ô đầu có `autofocus`), gõ bằng bàn phím tổng hợp (gap 40 ms), đọc giá trị qua AX. Mỗi phiên gõ trước một từ "warm " (bỏ qua kết quả) vì lần Tab/nhấp đầu rơi vào một nút. Sau đó 7 ca: `vaxng`→`vãng`, `ABC vax`→`ABC vã`, `haf nooij`→`hà nội`, `@Haf`→`@Hà`, `dduwowngf`→`đường`, `vaxng`→`vãng`, `ABC va` + 4 mũi tên trái + `x`→`ABxC va`.
  - R9 (`82ac991`): 7 phiên × 7 ca = **49/49 đúng**.
  - R8 (`f49cb09`): 7 phiên × 7 ca = **49/49 đúng**.
  - Tiêu điểm AX trong các phiên này là `AXTextField` (khác `AXWebArea` của phiên Selenium).
  - Kết luận: không phải thụt lùi trên Firefox người dùng thường gặp. Giả thuyết về `AXWebArea` phù hợp hơn với nguyên nhân là môi trường tự động hoá.
- **Hạn chế còn lại**: (1) chỉ 7 phiên mỗi bản, ít hơn yêu cầu 20 phiên, nên không loại trừ lỗi hiếm; (2) hồ sơ tạm, không có tiện ích hay cấu hình của người dùng; (3) trang cục bộ `file://`, chưa thử trang web thật; (4) vẫn chưa giải thích vì sao R8 qua còn R9 hỏng trong phiên Selenium: đó là khác biệt thật giữa hai bản khi tiêu điểm là `AXWebArea`, chỉ là điều kiện ít gặp.
- **Rủi ro hồi quy nếu sửa**: nới `verifyEnd` có thể cho phép xoá khi tiêu điểm đổi. Nên chỉ nới khi `focus` và `raw` cùng là một phần tử.

### B-03 · P2 · Zalo (ô tìm kiếm): từ đầu tiên trong ô trống không đổi dấu khi gõ nhanh

- **Điều kiện**: Zalo 26.12.10, ô "Tìm kiếm", ô đang trống, gõ từ đầu tiên.
- **Thực tế**: gap 40 và 20 ms: 0/10 (`vaxng`, `haf`, `ddường`, `dduwơngf`). Gap 70 và 100 ms: 10/10. Từ thứ hai trong cùng ô đổi dấu đúng. Chọn tất cả rồi gõ đè cũng đúng.
- **Thăm dò**: dừng 200 ms sau ký tự thứ nhất hoặc thứ hai thì cả từ đổi đúng (6/6). Dừng trước ký tự đầu không giúp (0/6). Tức là có một khoảng bất ổn sau phím đầu khi ô trống chuyển trạng thái và Zalo mở bảng kết quả.
- **R8**: giống hệt (0/10 ở 40 và 20 ms). Đây là lỗi cũ, không do R9.
- **Nguyên nhân**: chưa xác định. Nghi do bảng kết quả tìm kiếm mở sau phím đầu làm tiêu điểm hoặc giá trị AX tạm thời không khớp. Chưa kiểm tra bằng nhật ký của tKey.
- **Chưa thử**: khung soạn tin của Zalo, vì gõ vào đó có thể báo cho người khác.
- **Mức độ**: gõ 40 ms là rất nhanh. Người gõ bình thường 70–150 ms/phím ít gặp.

### B-04 · P3 · Teams: thỉnh thoảng mất dấu thanh cuối từ

- Trong ô soạn Teams (gap 40 ms), 2/40 từ mất phím cuối: `đươngf` thay vì `đường`, `viêtj` thay vì `việt`. Kết quả luôn là chữ thô, không hỏng dữ liệu. Chưa thử cùng bộ ca trên R8.

### B-05 · P3 · `contenteditable` rất lớn có nhiều emoji

- ≥ 60.000 đơn vị UTF-16 chứa emoji: không đổi dấu (0/5, 0/10). Giữ chữ thô, không mất dữ liệu. Nghi ngân sách thời gian AX bị vượt. Chưa xác nhận.

### B-06 · P3 · Telegram: lần gõ đầu sau khi tKey khởi động ra chữ thô

- 1 lần trên 1 lần: `ABC vax` giữ nguyên. Không lặp lại trong 12 lần đổi app và 180 lần gõ sau đó. Giống hiện tượng tiếp xúc lần đầu của Firefox và Chrome.

### Quan sát khác (không phải lỗi)

- **Giá trị AX chứa chuỗi giữ chỗ**: ô soạn Teams trống báo `Type a message\n` làm giá trị. tKey đã hoạt động đúng với nó ở ca không có `@`, nhưng đây là loại dữ liệu dễ làm sai phép đếm khi đọc đuôi chữ.
- **Safari**: tự viết hoa chữ đầu (`Hà Nội` thay `hà nội`) là hành vi của Safari. Hai lần Tab rơi vào ô mật khẩu (`•••••••`) là do thứ tự Tab của trang thử.
- **S6 R9 so với R8** (`ABC vax` so với `ABC vã`): thay đổi hành vi có chủ ý của R9. Người dùng gõ vào ô có `ng` được chọn thật sự không phải là gợi ý thì R9 đúng hơn. Nếu đó là gợi ý tự điền thật thì R9 xử lý ở ô bật tự điền.

### Chưa phủ

Gõ tắt (cần bật `expand`), Undo/Redo trong văn bản dài bằng tổ hợp phím tới nhiều ứng dụng, sleep/wake, khoá và mở khoá màn hình, ép thoát ứng dụng rồi mở lại, nâng cấp tKey khi đang gõ, đổi bố cục bàn phím, đổi Telex/VNI giữa từ, bật tắt tiếng Việt, ô mật khẩu giả ngoài trang thử, Game Mode, thanh địa chỉ thật của Chrome và Safari, ô tìm kiếm thông minh của Safari, hook mất và phục hồi, đọc trên máy dùng bàn phím vật lý.

## 8. Thụt lùi của R9

- **B-02 (Firefox)** từng là ứng viên thụt lùi. Trên Firefox thường R8 và R9 đều 49/49, nên chỉ còn là khác biệt trong phiên Selenium (tiêu điểm `AXWebArea`). Không còn thụt lùi chức năng nào được xác nhận.
- Độ trễ và CPU tăng nhẹ (mục 10). Không có thụt lùi chức năng nào khác trong các ca đã thử.
- Ngoài ra không thấy xoá nhầm chữ, không thấy phím tràn sang ô khác, không thấy `viã`.

## 9. Nguyên nhân gốc và vị trí mã

| ID | Tệp và dòng | Trạng thái |
|---|---|---|
| B-01 | `macos/Input.swift:661` (danh sách vai trò picker thiếu `AXStaticText`), `:665–699` (`editor` đi lên cha với `follow: false`), `:717–726` (thử lại 2 ms) | Đã xác nhận bằng chuỗi AX và đọc mã |
| B-02 | `macos/Input.swift:1408–1415` (`sameTarget(afterWait:)`), `:1442–1449` (`verifyEnd` cho mọi lần xoá), `:1861` (`finalCheck = erase > 0`), `:1878–1879` | **Giả thuyết**, chưa chứng minh. Chỉ ảnh hưởng khi tiêu điểm là `AXWebArea` không có vùng chọn |
| B-03 | Chưa xác định | Giả thuyết: bảng kết quả mở sau phím đầu |
| B-04, B-05, B-06 | Chưa xác định | Giả thuyết |

## 10. Số liệu hiệu năng

Chrome, 150 mẫu mỗi lần, gap 40 ms, đo từ phím đến khi giá trị ô thay đổi (bao gồm thời gian của trình duyệt):

| Chỉ số | R8 lần 1 | R8 lần 2 | R9 lần 1 | R9 lần 2 |
|---|---|---|---|---|
| p50 (ms) | 10,02 | 9,99 | 12,36 | 10,62 |
| p95 (ms) | 14,19 | 13,72 | 16,26 | 14,17 |
| p99 (ms) | 17,97 | 15,02 | 19,79 | 18,14 |
| max (ms) | 20,12 | 15,45 | 23,61 | 24,51 |
| CPU lúc gõ, trung bình (%) | 1,74 | 1,76 | 2,76 | 1,90 |
| CPU lúc rảnh, trung bình (%) | 0,037 | 0,030 | 0,037 | 0,021 |
| Footprint (MB) | 30 | 30 | 33 | 29 |

Cả 150/150 mẫu đều đúng ở cả hai bản. Chênh lệch p50 giữa R9 và R8 là khoảng +0,6 đến +2,4 ms. Hai lần chạy R9 khác nhau nhiều (12,36 so với 10,62 ms), nên phần lớn chênh lệch có thể là nhiễu từ tải máy. R9 có thêm lần đọc AX ở mọi phím xoá (mục 11), phù hợp với mức tăng nhỏ, nhưng số liệu chưa đủ để chứng minh.

- **Đọc AX**: chưa đo riêng p50, p95, p99. Thời gian ở trên gồm cả đường đi qua trình duyệt, nên không tách được thời gian lõi và độ trễ người dùng.
- **Lõi**: chạy `cargo` bench ở tài liệu R9, không đo lại ở đây.
- **Phím đầu sau khi đổi ứng dụng** (R9, Finder sang Chrome, gõ `as ` ở gap 5 ms): trì hoãn 250 ms: p50 25,5 ms, p95 31,0 (30/30). Trì hoãn 120 ms: 29/30 (một lần chỉ có `a`). Trì hoãn 600 ms: p50 26,2 (30/30). Không thấy khoản phạt phím đầu rõ ràng. Chưa đo trên R8.
- **RAM theo thời gian**: R9 RSS 62 MB lúc mới mở, khoảng 19 MB sau 1 giờ, khoảng 9–11 MB sau 4 giờ. RSS giảm là do hệ điều hành nén bộ nhớ, không thấy tăng. R8 chỉ theo dõi 24 phút: 86 MB lúc mới mở, 29–35 MB ở phút 20–24. Không có mốc 10/30/60 phút của R8 và không so được cùng thời điểm.
- **Mất hook và phục hồi, Game Mode, WASD**: chưa đo.

## 11. Nhận xét kiến trúc

**Tên ứng dụng vẫn được mã hoá cứng** trong `macos/Input.swift`, trái với tuyên bố của R9 là không thêm tên ứng dụng:

- Danh sách trình duyệt theo bundle id (khoảng dòng 56–67): Chrome (Canary, Beta), Edge, Brave, Arc, Vivaldi, Opera, Chromium, Cốc Cốc, Safari, Firefox, zen. Kèm host của Teams (`com.microsoft.teams2`).
- Danh sách ChatGPT/Codex (khoảng dòng 298–303, `com.openai.codex`, `chat`, `chatgpt`, `atlas`) và cờ AX theo ứng dụng (khoảng dòng 336–350).
- Spotlight (`com.apple.Spotlight`, khoảng dòng 1700), cùng `isBrowser`, `requiresRangeEdit`, `eraseByCodePoint`.
- Zalo và Telegram không có tên riêng: đây là cách đúng và hai app đó chạy tốt ngoài B-03.

Rủi ro: ứng dụng Electron/WebView mới (trình duyệt mới, biến thể) sẽ không có cờ AX và hành vi đúng, cho đến khi ai đó thêm vào danh sách.

**Hai lỗi chính trong báo cáo này đều là lỗi phân loại vai trò, không phải tên ứng dụng**: B-01 (`AXStaticText` trong danh sách) và B-02 (`AXWebArea` không có vùng chọn). Cả hai cho thấy nhận diện bằng danh sách vai trò cố định dễ vỡ. Phiên bản mới của Teams hay Firefox có thể đổi vai trò mà không báo trước.

**Nhất quán Windows và macOS**: nhãn địa chỉ dùng chung (`address_label` trong `core/lib.rs`) là hướng đúng. Phần nhận diện danh sách gợi ý và bước xác minh cuối thì mỗi nền tảng có cách riêng. Cần một tài liệu chung về "phần tử gợi ý nằm trên ô đang gõ".

### Đề xuất tổng quát

1. **Nhận diện popup theo cấu trúc, không theo vai trò của phần tử**: nếu tổ tiên gần nhất là danh sách/menu/popup và không có phần tử soạn nào có tiêu điểm, coi là "popup đang mở trên ô trước đó". Chi phí: một lần leo cây AX khi tiêu điểm không phải ô soạn. Rủi ro: dùng nhầm ô cũ, giảm bằng xác minh danh tính và giá trị trước khi xoá.
2. **Chuyển cờ trợ năng theo khả năng thay vì theo tên ứng dụng**: thử `AXManualAccessibility`, rồi `AXEnhancedUserInterface`, và nhớ kết quả theo tiến trình. Rủi ro: một số ứng dụng phản ứng chậm với cờ sai. Cần kiểm tra ở macOS cũ hơn.
3. **Cho phép tiêu điểm `AXWebArea` đã thử qua ghi vùng chọn** nhưng chỉ khi `focus` và `raw` là cùng một phần tử (B-02).
4. **Bật nhật ký chẩn đoán theo lần xoá bị từ chối** (lý do từ chối: danh tính, vùng chọn, ô bảo mật, hết ngân sách). Hiện không thể phân biệt các nguyên nhân từ bên ngoài, phải đoán như ở B-02 và B-03.
5. **Kiểm thử tự động bằng ô thật**: thêm một trang HTML có danh sách gợi ý giống Teams (`AXStaticText` trong `AXList`) vào `web-test`.

## 12. Đánh giá phương pháp (tự phản biện)

- Phím tổng hợp, không phải phím vật lý. Kết quả gap ≤ 12 ms không nên dùng làm tỷ lệ lỗi thực tế.
- Số lần lặp: nhãn ô chỉ 3 lần (không đạt yêu cầu ≥ 20). TextEdit, Telegram, Teams 20 lần. Ca chập chờn chưa đạt 100 lần.
- Mỗi ứng dụng chỉ thử một ô. B-02 chỉ thấy trên Firefox do Selenium điều khiển. Kiểm tra lại trên Firefox thường chỉ 7 phiên mỗi bản (yêu cầu ≥ 20), hồ sơ tạm, trang `file://`.
- Lần chạy đầu bộ thử Teams dùng Esc rồi Cmd+A, Backspace để xoá ô soạn. Esc đưa tiêu điểm ra khỏi ô soạn, nên Cmd+A và Backspace có thể đã tác động lên vùng tin nhắn. Kết quả của lần chạy đó bị loại. Bộ thử đã bỏ Esc ở các lần sau. Trong chat có một tin `2026H` lúc 15:46 mà người dùng xác nhận là của họ. Tin báo "This message has been deleted. Undo" ngày 8 tháng 10 chưa được làm rõ là do ai.
- Nhiễu máy: người dùng dùng máy trong lúc chạy, đôi khi ứng dụng khác lên trên cùng. Bộ thử dừng gõ khi ứng dụng đích không ở trên cùng, nên không phát phím nhầm.

## 13. Kết luận GO / NO-GO cho 0.3.9

**NO-GO. Không phát hành R9 `82ac991`, cũng không phát hành bản nháp 0.3.9 (`4001ecc`). Dùng main từ `7b9a96d` trở đi.** Kết luận này thay cho "GO có điều kiện" ở dưới. Hai lỗi được tìm ra sau khi báo cáo viết xong:

- **Firefox 162.0.2** chèn chữ mà không thay vùng chọn, nên `haf` ra `hàa` ở mọi ô. Báo cáo này đo trên 162.0.1 nên không thấy. Mã macOS của R9 giống hệt `77f120f`, bản đạt 6/15 ca trên Firefox 162.0.2. Main mới đạt 15/15.
- **Mất chữ khi gõ tay chồng phím**: `haf` ra `h`, `s]ar` ra `sa`. Người dùng gặp khi gõ thật, đo lại được trên `6eaa24b`. R9 chọn phím mang chữ bằng đúng dòng mã đó, còn `4001ecc` không kiểm tra phím đang giữ và có trường hợp gửi chữ bằng phím A. Đây là suy ra từ mã, chưa đo trực tiếp trên hai bản này. Phím giả `CGEvent` dùng trong báo cáo không làm lộ lỗi.

Cả hai đã sửa trên main, cách sửa và kết quả đo ở [nhận diện theo khả năng](capability-detection.md). Main đã được kiểm thử như một bản phát hành ở [mục 14](#14-kiểm-thử-main-31fd0c9-trước-khi-phát-hành-039).

### Kết luận trước đó (đã thay thế)

GO có điều kiện trên bản R9 `82ac991` (viết sau khi kiểm tra Firefox thường; trước nữa là NO-GO có điều kiện vì B-02). Các điều kiện còn lại: ghi B-01 và B-03 vào known-issues, chạy phần "Chưa phủ" ở mục 7 nếu muốn tuyên bố sẵn sàng đầy đủ:

- Không có bằng chứng về hỏng dữ liệu: không có xoá nhầm, không phím tràn ô, không `viã` trong các ca đã thử.
- Hai lỗi nặng nhất không do R9 gây ra và đều an toàn (chỉ ra chữ thô): B-01 (Teams `@`) và B-03 (Zalo gõ rất nhanh). Nên ghi vào `known-issues-0.3.9.md`.
- B-02 không tái hiện trên Firefox thường (R8 và R9 đều 49/49 trong 7 phiên), nên không còn chặn phát hành. Vẫn nên ghi chú rằng ở phiên Firefox do tự động hoá điều khiển R9 kém R8.
- R9 chưa chứng minh được lợi ích thực tế trên macOS: lỗi R8 (`AãC va`) không tái hiện, lỗi Teams chưa được sửa. Chi phí là độ trễ cao hơn một chút và có thể có thụt lùi Firefox.
- Phần chưa chạy ở mục 7 ("Chưa phủ") phải được chạy trước khi tuyên bố sẵn sàng phát hành.

Khuyến nghị: sửa B-01 theo đề xuất 1, chạy lại các ca mục 7 "Chưa phủ", và nếu cần độ tin cậy cao hơn cho B-02 thì tăng Firefox thường lên ≥ 20 phiên mỗi bản.

## 14. Kiểm thử main 31fd0c9 trước khi phát hành 0.3.9

**GO cho macOS**, với các giới hạn ghi ở dưới. Đo ngày 2026-12-22 trên macOS 15.7.7, Apple M1 Pro. Windows có kết luận riêng ở [nhận diện theo khả năng](capability-detection.md).

Kiểm tra tự động trên `31fd0c9`: `cargo test --locked` 108/108, `scripts/test.py`, `scripts/web-test.sh` và `build/preview` đều đạt.

Phần gõ thử dùng mã macOS của `7f7628e`. Từ đó tới `31fd0c9` chỉ có ký tự tạm của Windows thay đổi, mã chạy trên macOS không đổi. Trừ những chỗ ghi "một phần" hoặc "phím giả", phím được gửi ở tầng bàn phím và phím trước nhả sau phím sau, như gõ tay. Các chuỗi thường dùng: `haf nooij`, `s]ar`, `raf`, `dduwowngf`.

| Nơi gõ | Đúng | Ghi chú |
|---|---:|---|
| Teams, chat với chính mình, `@`, ô tìm kiếm | 25/25 | 18 ca tầng bàn phím, 7 ca phím giả |
| Trang dsvn.vn thật trong Edge, ứng dụng đã cài | 8/8 | |
| ChatGPT | 6/6 | |
| TextEdit | 4/4 | |
| Spotlight, ứng dụng đã cài | 8/8 | phím giả |
| Word, tài liệu trống | 1/1 | câu `haf nooij s]ar` |
| Excel, gõ thẳng lên ô trống | 1/1 | câu `haf nooij s]ar` |
| PowerPoint, khung chữ | 0/2 | 0.3.8 cũng vậy. Đã sửa, xem bên dưới |

Chrome, Edge, WebKit và Firefox 162.0.2 đã đo trên cùng mã, xem [nhận diện theo khả năng](capability-detection.md).

### PowerPoint

Ở `31fd0c9`, `haf nooij s]ar` giữ nguyên phím gốc trong khung chữ. Đã sửa ngay sau đó bằng quy tắc 11 ở [nhận diện theo khả năng](capability-detection.md). Đo lại trên bản sửa, phím gửi ở tầng bàn phím:

| Việc đã thử | Kết quả |
|---|---|
| 16 câu trong khung chữ, 45 đến 130 ms mỗi phím, có câu sửa bằng phím xoá | 16/16 |
| Hai ô bảng | 2/2 |
| Đang gõ dở thì bấm sang ảnh rồi gõ tiếp ngay, 0 đến 300 ms sau cú bấm | 6/6 lượt không có phím xoá nào tới ảnh |
| Gõ khi chọn tất cả các hình, và khi ở danh sách trang | không hình hay trang nào mất |

Sau khi sửa, đã chạy lại trên cùng bản: `cargo test` 108/108, `scripts/test.py`, `build/web-test`, `build/preview`, Chrome 24/24, Word, ô Excel và TextEdit đều đúng. Quy tắc mới chỉ xét khi tiêu điểm là khung cuộn.

Bản ứng dụng 0.3.9 (28) dựng cục bộ, đã cấp quyền Trợ năng: PowerPoint 5/5 câu và 3/3 lượt bấm sang ảnh, dsvn.vn trong Edge 8/8, ChatGPT 6/6, ô tìm kiếm Teams 4/4, Spotlight 3/3. Khung soạn và `@` trong Teams chưa gõ lại sau bản sửa.

### Giới hạn của kết luận

- Chưa có người gõ tay trên bản này ở những nơi trong bảng.
- Hộp chữ vẽ trong Excel không nhận tiếng Việt, vì Excel không báo tiêu điểm nào ở đó.
- Chưa thử Safari thật, Telegram, game, macOS 26 và máy Intel.
- Zalo chỉ đo trên bản trước các quy tắc 8 đến 10.
- Gói đã ký và công chứng chưa được dựng khi viết mục này.
