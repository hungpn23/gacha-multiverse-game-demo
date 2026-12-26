---
status: Done
milestone: 6
phase: rewrite
---
# 40 - Sinh và dọn bản đồ theo seed

## Sinh và dọn hàng

- Đầu lượt sinh từ Z = +10 đến −20. Sau khi Player đáp, sinh tiếp đến Z của Player trừ 20 nếu cần. Mốc Z kế tiếp bảo đảm mỗi hàng chỉ được sinh một lần trong lượt.
- Chọn loại hàng trước, dựng nền, dựng biên rồi sinh vật thể theo loại. Vật thể là con của hàng. Khi Z của hàng lớn hơn mốc cuộn camera cộng 10, dọn hàng cùng vật thể và dữ liệu ô chặn.
- Các hàng từ Z = −3 về phía sau là cỏ an toàn. Từ Z = −4, lượt rút 0–99 chọn đường ở 0–39, ray ở 40–51, sông ở 52–69 hoặc cỏ ở 70–99. Sau 3 hàng nguy hiểm liên tiếp, hàng kế là cỏ và bỏ lượt rút. Nếu đã có 2 hàng sông liên tiếp, kết quả sông kế tiếp chuyển thành cỏ.
- Mỗi hàng có nền chính rộng 25 ô và thêm 2 ô nền cỏ mỗi bên. Các cột từ −14 đến −6 và từ 6 đến 14 đặt khối cây xanh hoặc đá xám với tỷ lệ 50/50. Vùng đi được là X = −5 đến 5.

## Vật thể theo loại hàng

| Loại | Hành vi hiện tại |
|---|---|
| Cỏ | Từ Z = −4, rải cây đá trong vùng chơi, chừa X = 0. Tỷ lệ có vật cản tăng từ 14% đến 30% trong 80 hàng. Ghi ô chặn trước khi rải coin. Mỗi ô trống có 8% cơ hội sinh coin. Nhặt khi đáp đúng ô và cộng bộ đếm riêng. |
| Đường | Có vạch đường và 6–8 xe con, xe tải theo độ khó. Mỗi làn chọn chung hướng và tốc độ, các xe giãn đều và quay vòng tại X = ±18. Xe chạy qua cả ba trạng thái. Va chạm trong Playing dùng vị trí world. |
| Ray | Mỗi hàng sinh một tàu với hướng, tốc độ 40 đến dưới 44 và pha chờ ban đầu ngẫu nhiên. Sau mỗi chuyến, chờ 3 giây, nháy đỏ mặt ray trong 1 giây rồi tàu chạy. Tàu chỉ hiện và có thể cán Player trong pha chạy. |
| Sông | Mỗi hàng sinh 6 khúc gỗ có chiều dài riêng, cùng hướng và tốc độ, quay vòng tại X = ±18. Player được chở khi tâm còn nằm trong chiều dài khúc gỗ. Gỗ vẫn trôi khi Player bị giữ ở biên X = ±5. Hụt gỗ đỡ thì kết thúc lượt. Đáp sang hàng sông giữ X đang có, đáp xuống cỏ, đường hoặc ray thì làm tròn X. |

## RNG và chơi lại

Một RNG dùng chung cho loại hàng, biên và vật thể, khởi tạo bằng `RNG_SEED` khi mở game. Khi chơi lại, dọn map và ô chặn, đặt lại mốc sinh và bộ đếm chuỗi hàng rồi tiếp tục rút từ RNG hiện tại. HUD coin về 0 ở lượt mới.

## Mã hiện tại

[Sinh, dọn và reset hàng](../../src/world/systems.rs) · [Chọn loại hàng](../../src/world/resources.rs) · [Coin](../../src/game/coin/utils.rs) · [Xe](../../src/world/road/utils.rs) · [Tàu](../../src/world/rail/utils.rs) · [Gỗ](../../src/world/river/utils.rs) · [Va chạm và tiếp đất](../../src/game/systems.rs)
