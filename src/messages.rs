//! User-facing strings and the İleti Merkezi status code table.
//!
//! Laravel Rust 0.1 has no translation system, so the English set lives at module level and the
//! Turkish set in [`tr`]. [`describe`] maps a documented status code to both. Codes come from the
//! official "Durum Kodları ve Mesajları" page (see the README for the source).

/// Missing credentials.
pub const MISSING_CREDENTIALS: &str =
    "İleti Merkezi credentials are not configured. Set ILETIMERKEZI_KEY and ILETIMERKEZI_HASH in your .env file.";
/// Missing sender.
pub const MISSING_SENDER: &str =
    "No İleti Merkezi sender. Set ILETIMERKEZI_SENDER in your .env file or call sender() on the message.";
/// Missing recipient.
pub const MISSING_RECIPIENT: &str =
    "No İleti Merkezi recipient. Implement Receives<Iletimerkezi> on your notifiable or call to() on the message.";
/// Empty message text.
pub const EMPTY_MESSAGE: &str = "An İleti Merkezi message needs text.";
/// Nothing to send.
pub const NO_MESSAGES: &str = "There is nothing to send: the message list is empty.";
/// Description used when İleti Merkezi sends an unknown code.
pub const UNKNOWN_API_ERROR: &str = "Unknown İleti Merkezi API error";

/// The Turkish (`tr`) strings.
pub mod tr {
    /// Missing credentials.
    pub const MISSING_CREDENTIALS: &str = "İleti Merkezi kimlik bilgileri yapılandırılmamış. .env dosyanıza ILETIMERKEZI_KEY ve ILETIMERKEZI_HASH ekleyin.";
    /// Missing sender.
    pub const MISSING_SENDER: &str = "İleti Merkezi gönderici başlığı yok. .env dosyanıza ILETIMERKEZI_SENDER ekleyin veya mesajda sender() kullanın.";
    /// Missing recipient.
    pub const MISSING_RECIPIENT: &str =
        "İleti Merkezi alıcısı yok. Bildirim alıcınızda Receives<Iletimerkezi> uygulayın veya mesajda to() kullanın.";
    /// Empty message text.
    pub const EMPTY_MESSAGE: &str = "İleti Merkezi mesajının bir metni olmalı.";
    /// Nothing to send.
    pub const NO_MESSAGES: &str = "Gönderilecek bir şey yok: mesaj listesi boş.";
    /// Description used when İleti Merkezi sends an unknown code.
    pub const UNKNOWN_API_ERROR: &str = "Bilinmeyen İleti Merkezi API hatası";
}

/// A status code described in English and Turkish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Description {
    /// English text.
    pub en: &'static str,
    /// Turkish text (İleti Merkezi's own wording).
    pub tr: &'static str,
}

const fn d(en: &'static str, tr: &'static str) -> Option<Description> {
    Some(Description { en, tr })
}

/// Describe an İleti Merkezi status code, or `None` when it is not documented.
#[must_use]
pub fn describe(code: &str) -> Option<Description> {
    match code {
        "110" => d("Message is being sent.", "Mesaj gönderiliyor"),
        "111" => d("Message was sent.", "Mesaj gönderildi"),
        "112" => d("Message could not be sent.", "Mesaj gönderilemedi"),
        "113" => d("The order is still being sent.", "Siparişin gönderimi devam ediyor"),
        "114" => d("The order was sent.", "Siparişin gönderimi tamamlandı"),
        "115" => d("The order could not be sent.", "Sipariş gönderilemedi"),
        "200" => d("Operation successful.", "İşlem başarılı"),
        "400" => d(
            "The request could not be parsed. Check the JSON structure.",
            "İstek çözümlenemedi",
        ),
        "401" => d(
            "Invalid credentials. With a fixed IP configured, the request may come from another IP.",
            "Üyelik bilgileri hatalı",
        ),
        "402" => d("Insufficient balance.", "Bakiye yetersiz"),
        "403" => d("No active subscription found.", "Aktif abonelik bulunamadı."),
        "404" => d(
            "The API has no such method. Check the request URL.",
            "API istek yapılan yönteme sahip değil",
        ),
        "405" => d(
            "The subscription package has not enough quota for this operation.",
            "Bu işlemi yapmak için, abonelik paketinizde yeterli kota bulunmamaktadır.",
        ),
        "422" => d(
            "Some values in the request could not be validated.",
            "İstekte gönderilen bazı değerler doğrulanamadı.",
        ),
        "450" => d(
            "The sender is not approved for this account. Check case and extra spaces.",
            "Gönderilen başlık kullanıma uygun değil",
        ),
        "451" => d(
            "Duplicate order: the same text to the same recipients within 10 minutes.",
            "Tekrar eden sipariş",
        ),
        "452" => d(
            "The recipients are invalid, missing or blocked.",
            "Mesaj alıcıları hatalı",
        ),
        "453" => d(
            "The order is too large: the text exceeds seven SMS parts for its encoding.",
            "Sipariş boyutu aşıldı",
        ),
        "454" => d("The message text is empty.", "Mesaj metni boş"),
        "455" => d(
            "Order not found, or it is no longer waiting to be sent.",
            "Sipariş bulunamadı",
        ),
        "456" => d(
            "The order's send date has not arrived yet.",
            "Sipariş gönderim tarihi henüz gelmedi",
        ),
        "457" => d(
            "The send date format is invalid. Use dd/MM/yyyy HH:mm.",
            "Mesaj gönderim tarihinin formatı hatalı",
        ),
        "458" => d(
            "The date range is invalid or longer than 10 days.",
            "Tarih aralığı hatalı.",
        ),
        "459" => d("The sender cannot be empty.", "Başlık kısmı boş olamaz"),
        "460" => d(
            "The sender must be at most 11 characters and contain no Turkish characters.",
            "Başlık 11 karakterden fazla olmamalı ve Türkçe karakter içermemelidir.",
        ),
        "466" => d("Invalid number.", "Hatalı numara"),
        "467" => d("Document information is missing.", "Evrak bilgisi eksik"),
        "468" => d(
            "Set whether the message is checked against IYS (iys 1 or 0).",
            "IYS üzerinden sorgulama yapılıp, yapılmayacağını ayarlamalısınız.",
        ),
        "469" => d(
            "Choose the IYS list: BIREYSEL or TACIR.",
            "IYS listenizi seçmelisiniz, BIREYSEL veya TACIR.",
        ),
        "470" => d(
            "Set your IYS brand code in the İleti Merkezi panel.",
            "IYS kodunuzu ayarlamalısınız.",
        ),
        "475" => d(
            "At most 5000 recipients per request.",
            "Alıcı sayısı 5000 kişiyi geçemez.",
        ),
        "503" => d(
            "The service is temporarily unavailable.",
            "Sunucu geçici olarak servis dışı",
        ),
        _ => None,
    }
}
