---
status: To Do
milestone: 6
phase: rewrite
---
# 40 - Sinh và dọn bản đồ theo seed

Thay map thử bằng các hàng cỏ, đường, ray và sông sinh dần. Sinh cây đá, coin, xe con, xe tải, tàu và gỗ theo loại hàng. Chơi lại với cùng seed và cấu hình thì dựng lại cùng map.

## Thứ tự sinh map

1. Khởi tạo RNG chung bằng seed, hai bộ đếm chuỗi nguy hiểm và chuỗi sông bằng 0, hàng kế tiếp bằng Z = 10. Sinh lần lượt 10, 9, …, 0, −1, … đến hàng Player đang đứng trừ 20, tính cả hàng cuối.
2. Với mỗi hàng, tạo entity hàng và dựng biên trước. Biên dùng RNG riêng, đồng thời ghi ô chặn. Nền chính từ X = −12 đến 12, vùng Player đi được từ −5 đến 5.
3. Tính độ khó theo hàng bằng `clamp((-z - 4) / 80, 0, 1)`. Từ Z = −3 trở về sau, ép cỏ an toàn. Khi đã có 3 hàng nguy hiểm liền nhau, ép cỏ tiếp theo. Cả hai trường hợp ép cỏ đều bỏ lượt rút RNG chọn loại hàng.
4. Nếu được rút số, rút một số nguyên 0–99 từ RNG chung. 0–39 là đường, 40–51 là ray, 52–69 là sông nếu chưa có 2 hàng sông liên tiếp, các trường hợp còn lại là cỏ. Nếu đã có 2 sông liên tiếp, kết quả thuộc khoảng sông chuyển thành cỏ. Cập nhật hai bộ đếm dựa vào loại hàng thực sự được chọn.
5. Dựng nền đúng loại và sinh vật thể của hàng theo bảng dưới. Gắn vật thể vào entity hàng để dọn cùng nhau.

| Loại hàng | Thứ tự |
|---|---|
| Đường | Dựng vạch, chọn hướng, tốc độ, pha ban đầu và sinh xe con/xe tải. Số lượng và tốc độ tăng theo độ khó. |
| Ray | Dựng ray và đèn, chọn hướng, tốc độ và pha chờ đầu của tàu. |
| Sông | Chọn hướng, tốc độ và pha ban đầu của làn, rồi sinh các khúc gỗ có chiều dài riêng. |
| Cỏ | Hàng an toàn chỉ có coin cố định tại X = 0, Z = −1. Từ Z = −4 trở đi, rải cây đá trước, ghi ô chặn, rồi rải coin ở các ô chưa bị chặn. Cây đá chừa X = 0 và tăng xác suất theo độ khó. |

## Quy tắc RNG

- RNG chung dùng để chọn loại hàng và rải cây đá trên cỏ. Duyệt X từ nhỏ đến lớn, bỏ X = 0 trước khi rút số cho cây đá. Đổi số lần hoặc thứ tự rút ở một hàng cỏ có thể đổi loại các hàng sau.
- Biên, xe, tàu, gỗ và coin dùng RNG riêng theo seed và Z của hàng. Legacy dùng seed XOR Z, thêm XOR lần lượt 90 cho biên, 14 cho tàu, 15 cho gỗ và 17 cho coin. Xe dùng seed XOR Z trực tiếp.
- Coin kiểm tra ô chặn trước khi rút số. Vì vậy thay ô cây đá có thể đổi vị trí coin của cùng hàng dù RNG coin tách riêng.
- Nếu cần cùng map với legacy, giữ thuật toán RNG, seed, kiểu và khoảng lấy số, thứ tự duyệt và điều kiện bỏ lượt rút.

## Vòng đời hàng và kiểm tra

- Sinh tiếp từ hàng kế tiếp đã lưu. Dọn hàng có Z lớn hơn mốc cuộn camera cộng 10, cùng các entity con và dữ liệu ô chặn.
- Khi chơi lại, dọn các hàng cũ, xóa ô chặn và reset RNG, hàng kế tiếp, hai bộ đếm. Dùng vị trí đã đáp của Player để tính mốc sinh tiếp.
- Thay các lần spawn cố định của map thử bằng hàng sinh. Coin đầu cũng đi qua đường sinh hàng để mỗi lượt chỉ có một coin ở ô đó. Giữ logic nhặt, chuyển động và va chạm đang dùng, nối chúng với dữ liệu từng hàng.
- Thử cùng seed qua hai lượt. So chuỗi loại hàng, cây đá, coin và thông số xe, tàu, gỗ. Kiểm tra không có quá 3 hàng nguy hiểm hoặc quá 2 hàng sông liên tiếp, coin tránh ô chặn, và chạy xa thì dọn được hàng cũ.

## Đối chiếu

[Thứ tự sinh và dọn hàng](../../legacy-src/scene/generation.rs) · [Thông số](../../legacy-src/config.rs) · [Cây đá](../../legacy-src/scene/terrain.rs) · [Xe và tàu](../../legacy-src/scene/traffic.rs) · [Gỗ](../../legacy-src/scene/river.rs) · [Coin](../../legacy-src/scene/coins.rs)
