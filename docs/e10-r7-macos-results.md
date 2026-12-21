# E10 R7 · Kết quả kiểm thử macOS

[Bàn giao R7](e10-r7.md) · [macOS R6](e10-r6-macos-results.md) · [Windows R6](e10-r6-windows-results.md) · [Lỗi đã biết của 0.3.9](known-issues-0.3.9.md) · [Lịch sử](e10-history.md)

Kiểm thử `main` [f44cd6f](https://github.com/mtoan2111/tKey/commit/f44cd6f028939ffbb5f713d8b4d264fc14001241) (đã gộp PR #40) trên macOS, đối chiếu với [7be9965](https://github.com/mtoan2111/tKey/commit/7be996547c0cc3b83d57184e2f5032928c586c4c) (R6). Chưa đóng gói, chưa phát hành, không tạo tag. R7.1 chỉ có trên Windows nên không thử ở đây.

**Máy thử:** macOS 15.7.7, Apple M1 Pro, bàn phím vật lý. Hai bản dựng cục bộ bằng `python3 scripts/macos.py`, chữ ký ad-hoc (0.3.9, bản 27 cho f44cd6f). Nguồn gõ Telex, gõ tắt tạm tắt khi đo rồi hoàn nguyên. Mỗi lúc chỉ chạy một tKey. Chrome 159, Firefox 162, Edge 159, hồ sơ tạm cho mọi trình duyệt (không dùng hồ sơ thường của người dùng).

**Phương thức phát phím.** Một tiến trình phụ ngoài repo phát `CGEvent` vào phiên đăng nhập, nên bộ gõ của tKey nhìn thấy như phím thật (mã phím thật, khoảng cách và kiểu nhả/giữ chồng chọn được). Selenium chỉ đọc lại nội dung ô; `send_keys` của WebDriver không được dùng vì nó đi vòng qua tKey. Phép thử dừng nếu ứng dụng trên cùng không phải trình duyệt đang thử. Đây không phải gõ tay: người gõ thật có thể khác. Mã thử không đưa vào Git.

## 1. Kiểm thử tự động (đạt)

| Bước | Kết quả |
|---|---|
| `python3 scripts/test.py` và `--sanitize` | đạt |
| `cargo test --locked` | 46 + 6 + 16 + 33 ca đạt; 2 + 4 ca `ignored` |
| `sh scripts/web-test.sh && ./build/web-test` | đạt |
| `sh scripts/preview.sh && ./build/preview` | đạt, gồm kiểm tra bảo vệ ô, con trỏ, WebView2 và thử lại AX |
| `cargo test --locked --release --test bench -- --ignored` | 4/4 đạt |
| `cargo test --locked --lib live_release -- --ignored --nocapture` | đạt: xác minh macOS.pkg, Windows x64, x86, arm64 của 0.3.8. Không đổi thiết lập TLS, không gặp `UnknownIssuer` trên máy này |
| `python3 scripts/macos.py` | dựng được tKey 0.3.9 (bản 27) |

## 2. R7.2 · Ô đầu tiên của Firefox (đã cải thiện, chưa hết)

Bốn ca (`haf`, `haf nooij`, `vaxng`, `cacs xoas`) × 20 lần mở Firefox mới, khoảng cách 40 ms, thứ tự ô đầu xoay giữa input, textarea, contenteditable. Mỗi lần: ô đầu, lại ô đầu, rồi ô thứ hai.

| | R6 | R7 |
|---|---|---|
| Ô đầu, mở mới | 0/80 | **60/80** |
| Lại ô đầu | 0/80 | 60/80 |
| Ô thứ hai | 80/80 | 78/80 |
| Đã chạy sẵn, chờ 8 giây | 76/80 | 75/80 |

R7: 16 trong 20 lần mở hết lỗi hoàn toàn; 4 lần vẫn lỗi cả ô đầu lẫn lần lặp lại, rồi chữ chuyển đúng khi sang ô khác. Mỗi ca ở ô đầu 15/20 như nhau. Thử quay lại ô đầu sau khi sang ô khác (5 lần mở mới, R7): ô đầu 2/5, ô đầu lặp 2/5, ô thứ hai 5/5, rồi ô đầu, contenteditable, ô đầu đều 5/5. R6 là 0/5, 0/5, 5/5, 5/5, 5/5, 5/5. Kiểu lỗi không đổi (chữ thô, không mất ký tự, không sửa nhầm ô); chỉ giảm tần suất. R7.2 **đạt một phần**.

## 3. Chrome mở mới: lỗi cả phiên (có ở R6 và R7, không phải hồi quy)

Lần đầu bộ 10 phiên Chrome mới cho R6 37/40 ô đầu và R7 27/40; để biết đó là hồi quy hay nhiễu, chạy lại hai bản bằng cùng một kịch bản, **20 phiên mới mỗi bản** (`vaxng`, ô đầu, lặp lại ô đầu, ô thứ hai):

| | R6 | R7 |
|---|---|---|
| Phiên đạt cả ba lần | 7/20 | 11/20 |
| Phiên lỗi lần đầu rồi tự hết | 8/20 | 1/20 |
| Phiên lỗi **cả ba lần** (không đổi dấu ở bất kỳ ô nào) | 5/20 | 8/20 |
| Ô đầu đạt | 7/20 | 11/20 |

Hiện tượng: một phần phiên Chrome không bao giờ đổi dấu cho đến khi thoát trình duyệt. Chờ 6 giây, đổi sang ô khác hoặc tab mới không cứu được; ô chỉ chứa chữ thô (`vaxng`), tKey không dùng CPU bất thường. Trong một phiên đang lỗi, sau khi một tiến trình khác đọc `AXFocusedUIElement` của Chrome (công cụ `axinfo` của phép thử), lần gõ sau đạt. Giả thuyết (**chưa chứng minh**): cây trợ năng của Chrome chưa bật trong lần liên hệ đầu, lần dò 50 ms của tKey không đủ để đánh thức nó, rồi phiên giữ trạng thái đó. Ở R7 ô đầu tốt hơn, nhưng tỉ lệ phiên lỗi hẳn (8/20) không thấp hơn R6 (5/20) ở cỡ mẫu này. Cần kiểm lại trên máy khác. Chrome đã chạy sẵn: 40/40 ở R7.

## 4. R7.3 · Độ trễ, CPU, RAM (Chrome, ô input, 150 mẫu `as ` → `á`, khoảng cách 40 ms)

| | R6 | R7 |
|---|---|---|
| Đúng | 150/150 | 150/150 |
| Độ trễ p50 / p95 / p99 / max / min | 12,14 / 17,28 / 21,53 / 25,15 / 5,01 ms | 12,31 / 17,15 / 19,81 / 23,23 / 4,36 ms |
| CPU tKey, rảnh (trung bình / cực đại) | 0,04 % / 0,6 % | 0,04 % / 0,4 % |
| CPU tKey, đang gõ (trung bình / cực đại) | 2,68 % / 3,4 % | 2,77 % / 3,5 % |
| RSS tối đa | 40,5 MB | 65,2 MB |
| Footprint (`footprint`) | 31 MB | 30 MB |

Độ trễ là từ lúc phát phím `s` đến lúc trang nhận sự kiện `input`, đã gồm cả trình duyệt, không phải chỉ thời gian xử lý của tKey. RSS R7 cao hơn khoảng 25 MB nhưng footprint như nhau (chênh có thể do trang bộ nhớ dùng chung); chưa phân tích thêm. **Không đo được** thời gian callback, thời gian chờ AX và số lần hết hạn trong tKey vì bản dựng không xuất số đó; chưa đo "từ đầu và từ sau" riêng. Trang đổi giá trị sau khi tKey gửi: không có (150/150 giá trị cuối đúng).

## 5. R7.4 · Edge, ô có gợi ý ("Ga đi")

Không có trang bán vé thật. Dùng trang cục bộ với ô input thường (f1) và ô combobox giả có gợi ý (f4), 10 lần mỗi ca, xoá ô bằng phím (xem mục 8).

| Trình duyệt | Ô | `haf` | `haf noi` | `haf nooij` |
|---|---|---|---|---|
| Edge 159 | f1 | 10/10 | 10/10 | 10/10 |
| Edge 159 | f4 | 10/10 | 10/10 | 10/10 |
| Chrome 159 | f1 | 10/10 | 10/10 | 10/10 |
| Chrome 159 | f4 | 10/10 | 10/10 | 10/10 |

AX: ô thường `AXTextField`, `AXValueAutofillAvailable`; ô gợi ý `AXComboBox`, `AXAutocompleteValue=list`, `AXHasPopup=1`, `AXPopupValue`. Khoảng 50/250 ms sau phím không đo. Với DevTools bật (`--auto-open-devtools-for-tabs`) phím rơi vào DevTools (vật thể lấy nét là `AXGroup` hoặc `AXRow`), nên 0/10 ở mọi ca là **giới hạn của phép thử**, không phải kết quả của tKey. **R7.4 vẫn mở**: trang "Ga đi" thật chưa có, mô phỏng không tái hiện được lỗi.

## 6. R7.5 · Gõ chồng, Backspace, `do` + 8 `w` (Chrome, ô input, 5 lần mỗi ô)

Hai kiểu: "nhả ngay" và "giữ chồng". Số đạt/5:

| Ca | Kiểu | 40 ms R6 → R7 | 12 ms | 5 ms | 2 ms |
|---|---|---|---|---|---|
| `vaxng` → `vãng` | nhả ngay | 5 → 5 | 3 → 4 | 0 → 0 | 0 → 0 |
| `vaxng` | giữ chồng | 5 → 5 | 2 → 3 | 0 → 0 | 0 → 0 |
| `vax123456789` | nhả ngay | 5 → 5 | 3 → 3 | 0 → 1 | 0 → 0 |
| `vax123456789` | giữ chồng | 5 → 5 | 4 → 3 | 0 → 0 | 0 → 0 |
| `usser` → `user` | nhả ngay | 5 → 5 | 4 → 4 | 0 → 1 | 0 → 0 |
| `usser` | giữ chồng | 5 → 5 | 4 → 5 | 0 → 0 | 0 → 0 |
| câu 12 từ | nhả ngay | 5 → 5 | 5 → 5 | 0 → 0 | 0 → 0 |
| câu 12 từ | giữ chồng | 5 → 5 | 5 → 5 | 0 → 1 | 0 → 0 |

- Khác biệt R6 và R7 nằm trong nhiễu, không có xu hướng rõ. Từ 12 ms: ca hỏng ra chữ thô (`vaxng`) hoặc mất thanh (`úsẻ`), không mất ký tự và không nhân đôi. Từ 5 ms trở xuống chuỗi bị cắt (`va`, `us`, `ú`) hoặc còn chữ thô; 2 ms (khoảng 500 phím/giây) vượt giới hạn của người gõ.
- `awsd` + Backspace + `s`: `ăs` ở 40 ms (cả hai kiểu), `ăs` hoặc `ăss` ở 12 ms, `ăss` hoặc `ắs` ở 5 ms; không thấy `ắăs`, `ưs` (R6 và R7 như nhau).
- `do` + 8 `w`: `dowwwwwww` (7 chữ `w`) ở 40 và 12 ms, khớp kỳ vọng R7.5 ("do + 7w"); từ 5 ms có `dowưwwwww`, `dowưwưwưwư`, `dowwwwwwww`.
- `vaã`: không gặp. Mất phím: có ở nhịp ≤ 5 ms (chuỗi bị cắt). `baos`, Space, Backspace, `s` (kỳ vọng `báo`) **không thử riêng**.
- Cocoa: `RapidInput` (sáu loại ô × bốn nhịp, 24 ca/lượt, 4 lượt R7). Số dấu cách luôn khớp (504/504, riêng một lượt 501/504 do ca 2 ms).

| | R6 (3 lượt) | R7 (4 lượt) |
|---|---|---|
| Ca hỏng/24 | 7, 8, 8 | 6, 6, 6, 8 |
| Nhịp 12 ms | đạt hết | đạt hết |
| Nhịp 5 ms | 0–2 ca hỏng/lượt | 0–1 ca hỏng/lượt |
| Nhịp 2 ms | hỏng mọi loại ô | hỏng mọi loại ô |

## 7. Hồi quy (Chrome, ô input, 5 lần mỗi ca)

| Ca | R6 | R7 |
|---|---|---|
| Câu dài `tôi yêu tiếng việt` | 5/5 | 5/5 |
| Xoá vài ký tự rồi gõ tiếp | `tôi yêu tiếng vnam` (đúng, 5/5) | như R6 |
| `vabk` Backspace ×2 `x` | `vã` 5/5 | `vã` 5/5 |
| Con trỏ Left rồi gõ `x` | `vx a` (đúng, 5/5) | như R6 |
| Con trỏ Left rồi sửa dấu từ trước | `chsao` | như R6 |
| Chọn hết rồi gõ | `vãng` 5/5 | 5/5 |
| Left/Right giữa từ | 5/5 | 5/5 |
| Ô mật khẩu giả (chữ thô) | `vaxng` 5/5 | 5/5 |
| Hai ô cùng nội dung (`va` ở ô 1, gõ `x` ở ô 2 qua JS focus) | `x` mất, 0/5 | như R6 |

Không thấy sửa nhầm ô, xoá vùng chọn, ký tự mất hay nhân đôi ở nhịp 40 ms. Ca "hai ô cùng nội dung" giữ nguyên ở cả hai bản; JS đặt sẵn giá trị và tiêu điểm nên rất có thể là tác động của bộ máy gõ tKey đang giữ từ cũ, chưa phân tích thêm. Không thử bằng nhấp chuột (phép thử chỉ có phím).

## 8. Giới hạn của phép thử và cách tránh nhiễu

- tKey giữ bộ đệm từ riêng. Xoá ô bằng JS (`value=''`) không báo cho tKey, nên ca kết thúc không bằng dấu cách (`haf`, `tooi`) cho kết quả sai giả ở lần sau. Mọi số liệu ở trên xoá ô bằng phím (dấu cách, Cmd+A, Backspace).
- Ô có DevTools mở không đánh giá được bằng cách này (xem mục 5).
- Ở Chrome, 10 phiên đầu cho R6 37/40 và R7 27/40; 20 phiên chạy lại cho thấy đó là nhiễu của lỗi cả phiên ở mục 3. Số 10 phiên không dùng làm bằng chứng.
- Một lần thử R6 bị mất quyền Trợ năng khi bật quyền cho R7 (mỗi bản dựng ad-hoc phải cấp quyền lại), cả 20 phiên lúc đó ra chữ thô và đã bỏ khỏi kết quả.

## 9. Chưa kiểm tra

- Trang "Ga đi" thật, Edge với DevTools mở, đo vai trò AX/nhánh/vùng chọn ở mốc 50/250 ms (R7.4).
- Telegram, ChatGPT (cần cấp quyền điều khiển máy), Game Enter / T / Auto.
- Thanh địa chỉ và hồ sơ trình duyệt thường của người dùng (chỉ dùng hồ sơ tạm).
- Thời gian callback, thời gian chờ AX, số lần hết hạn trong tKey, tách "từ đầu" và "từ sau" (không có số xuất ra).
- `baos` Space Backspace `s`; nhấp chuột để dời con trỏ; gõ tay thật bằng phím vật lý.
- Safari, VNI, ô mật khẩu thật, macOS 26, RapidInput trên mốc 4001ecc.

## 10. Kết luận

R7 **không hồi quy** so với R6 ở các ca thử trên macOS (nhịp 40/12 ms, độ trễ, CPU, hồi quy, Edge/Chrome). Cải thiện đo được: ô đầu Firefox mở mới từ 0/80 lên 60/80. Còn mở: Firefox vẫn lỗi ở ô đầu trong 4/20 lần mở; Chrome mở mới có lỗi cả phiên (R6 5/20, R7 8/20) cần điều tra riêng; "Ga đi" thật chưa kiểm được; các nhịp ≤ 5 ms vẫn hỏng.
