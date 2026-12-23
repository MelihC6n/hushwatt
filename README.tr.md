# HushWatt

Windows 11 için küçük bir tepsi uygulaması. **Performans**, **Dengeli** ve **Sessiz** arasında geçiş yapar; priz ve batarya için ayrı seçim tutar.

[English](README.md)

> Erken sürüm. Şimdilik tek dizüstünde denendi (HP ZBook Studio 15.6 G8, i9-11950H).

![HushWatt penceresi: Dengeli seçili, notta enerji tasarrufunun açık olduğu yazıyor](site/app-tr.png)

## Neden

HP dizüstümde tek bir şey istiyordum: güç modunu tek tıkla değiştirmek ve değiştiğini görmek. Denediğim HP araçları eskiydi ya da tepki vermiyordu. Windows 11 ise bu ayarı Ayarlar uygulamasının içinde tutuyor.

Uygulamayı iki bulgu biçimlendirdi:

- **Seçtiğin mod her zaman çalışan mod değildir.** Enerji tasarrufu açıkken, prizde bile, Windows seçimini saklar ama verimlilik modunu uygular. HushWatt yanlış modu göstermek yerine bunu söyler.
- **"En iyi güç verimliliği" tek başına sessiz mod değildir.** Deneme cihazında, prizde ve tam yükte, "En iyi performans" kadar güç çekti ve onun kadar ısındı. Bu yüzden Sessiz mod işlemci hızını da sınırlar.

## Modlar ne yapar

| Mod | Windows güç modu | İşlemci hız sınırı |
|---|---|---|
| Performans | En iyi performans | yok |
| Dengeli | Dengeli | yok |
| Sessiz | En iyi güç verimliliği | temel hızın yaklaşık 1,3 katı, varsayılan ayarda 2,3–3,6 GHz (ayarlanabilir) |

Prizde, bütün çekirdekler yüklüyken ölçüldü:

| | İşlemci gücü | İşlemci sıcaklığı | Hız |
|---|---|---|---|
| Performans | 51 W | 97 °C | %100 |
| Dengeli | 46 W | 97 °C | %98 |
| Sınırsız verimlilik modu | 50 W | 97 °C | %101 |
| 3,4 GHz sınırı (Dengeli) | 24 W | 72 °C | %79 |
| Sessiz (verimlilik ve 3,4 GHz, tek tur) | 27 W | 65 °C | %76 |

Fan sesi ve batarya kullanımı ölçülmedi.

**Ekran kartı yoğun çalışırken Sessiz mod işe yaramaz.** Aynı dizüstünde, prizde, yapay bir yük RTX A3000'i hem Dengeli'de hem Sessiz'de (3,0 GHz) 65 W sınırında ve yaklaşık 78 °C'de tuttu; kartın hızı da aynıydı. Oyunlarda kare hızı sınırı daha etkilidir.

## Kurulum

[HushWatt-Setup.exe](https://github.com/MelihC6n/hushwatt/releases/latest) dosyasını indirip çalıştır. Yalnız senin hesabına kurulur, yönetici yetkisi istemez, Başlat menüsüne eklenir, Windows ile başlar (kapatabilirsin) ve kurulduğunu görmen için penceresini bir kez açar. Yeni sürümün kurulum dosyası ayarlarını koruyarak günceller. Kaldırmak için Ayarlar > Uygulamalar > Yüklü uygulamalar.

Dosya henüz imzalı değil; Windows SmartScreen uyarı gösterebilir.

Hız sınırı, Windows ile başlatma, ekran göstergesi, kısayol ve dil penceredeki çarkın altındadır.

## Bilgisayarında neyi değiştirir

- Her güç kaynağı için Windows güç modunu, Windows'un belgelenmiş işlevleriyle.
- Sessiz modda, etkin güç planının "en yüksek işlemci frekansı" değerini. Özgün değer önce `%LOCALAPPDATA%\HushWatt\restore.txt` dosyasına yazılır; Sessiz'den ayrılınca, uygulamadan çıkınca ya da oturumu kapatınca geri yüklenir.

Uygulama zorla kapatıldıysa yeniden aç ya da `hushwatt.exe --restore` çalıştır.

Hız sınırı Windows'a iletilen bir istektir ve tek Intel dizüstünde denendi; diğer işlemciler için aralık hesapla belirlendi. Program dizüstüler için yapıldı, masaüstünde Windows modlarının etkisi az olabilir.

Yönetici yetkisi, sürücü, arka plan hizmeti ya da ağ erişimi gerekmez. Sınırlar, diğer araçlar ve derleme adımları için [İngilizce README](README.md)'ye bak.

## Yardım ve geri bildirim

[Hata ya da cihaz sonucu bildir](https://github.com/MelihC6n/hushwatt/issues/new/choose) veya [Discussions](https://github.com/MelihC6n/hushwatt/discussions) bölümünde sor. Türkçe yazabilirsin.

## Lisans

MIT. HP ile bağlantısı yoktur. HP ve ZBook adları yalnız deneme cihazını tanımlamak için geçer.
