//! Kol kenarlari (`LARP_PAD_KENAR=1`, kapali iken hicbir sey degismez).
//!
//! Oyun her kolun "su anki" okumasini girdi guncellemesi basina bir kez
//! ister ve gecmise bakmaz (`stats.rs`). 30 fps'te iki istek arasi ~33 ms;
//! yoklama 8 ms'de bir. Bir basma ve birakma (ya da birakma ve yeniden
//! basma) iki istek arasina sigarsa oyun o kenari hic gormez: ates spam'inde
//! basislar kaybolur, silah durur.
//!
//! Burada her istek, en son verilen okumadan sonraki kayitlara bakar. Bir
//! dugme, en son verilenden farkli olup en yeniye gelmeden geri donduyse
//! (gecici bir kenar), o kayit verilir; tetiklerde ayni sey bir esik
//! payiyla (bir yone gidip geri donen tetigin uc noktasi). Boylece her
//! basis ve birakis en az bir istekte gorunur. Gecici bir sey yoksa en yeni
//! okuma verilir (bugunku gibi). En yeniden [`EN_COK_GECIKME`] daha eski bir
//! kayit verilmez: uzun bir duraklamadan sonra eski basislar tekrar oynatilmaz.

use std::sync::OnceLock;

use super::PadState;

/// Tetigin gidip donmesi icin en az bu kadar degismesi gerekir (0..1).
const TETIK_PAY: f32 = 0.2;
/// En yeni okumadan bundan daha eski bir kayit verilmez (mikrosaniye).
const EN_COK_GECIKME: u64 = 100_000;

/// `LARP_PAD_KENAR=1`: kenarlar sirayla verilir.
pub(super) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_PAD_KENAR").is_ok_and(|v| v.trim() == "1");
        if on {
            tracing::info!("kol kenarlari (LARP_PAD_KENAR=1): kisa basis/birakislar oyuna sirayla verilir");
        }
        on
    })
}

/// `base` en son verilen durum, `later` ondan sonraki kayitlar (eskiden
/// yeniye; zaman damgasi mikrosaniye, son eleman en yeni, bos degil).
/// Donus: `later` icinde bu istekte verilecek kaydin yeri.
pub(super) fn choose(base: &PadState, later: &[(u64, PadState)]) -> usize {
    let n = later.len();
    let newest = n - 1;
    if n == 1 {
        return newest;
    }
    let sinir = later[newest].0.saturating_sub(EN_COK_GECIKME);
    let mut best = newest;
    // Dugmeler: i'de base'den farkli olup daha sonra base'e donen bitler.
    let mut geri_donen = 0u32;
    let mut dugme = newest;
    for i in (0..newest).rev() {
        geri_donen |= !(later[i + 1].1.buttons ^ base.buttons);
        let fark = later[i].1.buttons ^ base.buttons;
        if fark & geri_donen != 0 && later[i].0 >= sinir {
            dugme = i;
        }
    }
    best = best.min(dugme);
    // Tetikler: base'den bir yone TETIK_PAY'dan fazla gidip sonra o noktadan
    // TETIK_PAY'dan fazla geri gelen ilk gidisin uc noktasi.
    let tetikler: [fn(&PadState) -> f32; 2] = [|p| p.left_trigger, |p| p.right_trigger];
    for tetik in tetikler {
        let b = tetik(base);
        let geri_gelir = |i: usize, yon: f32| (i + 1..n).any(|j| (tetik(&later[j].1) - tetik(&later[i].1)) * yon < -TETIK_PAY);
        let Some(mut i) = (0..newest).find(|&i| {
            let s = tetik(&later[i].1) - b;
            s.abs() > TETIK_PAY && later[i].0 >= sinir && geri_gelir(i, s.signum())
        }) else {
            continue;
        };
        let yon = (tetik(&later[i].1) - b).signum();
        while i + 1 < newest
            && (tetik(&later[i + 1].1) - tetik(&later[i].1)) * yon > 0.0
            && geri_gelir(i + 1, yon)
        {
            i += 1;
        }
        best = best.min(i);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pad(buttons: u32, rt: f32) -> PadState {
        PadState { buttons, right_trigger: rt, ..Default::default() }
    }

    #[test]
    fn iki_istek_arasi_bas_birak_kaybolmaz() {
        let base = pad(0, 0.0);
        assert_eq!(choose(&base, &[(0, pad(1, 0.0)), (8_000, pad(0, 0.0))]), 0);
    }

    #[test]
    fn birak_yeniden_bas_kaybolmaz() {
        let base = pad(1, 0.0);
        assert_eq!(choose(&base, &[(0, pad(0, 0.0)), (8_000, pad(1, 0.0))]), 0);
    }

    #[test]
    fn basili_tutmak_ve_tek_kayit_en_yeni() {
        let base = pad(0, 0.0);
        assert_eq!(choose(&base, &[(0, pad(1, 0.0))]), 0);
        // A basili kaldi, B eklendi: gecici bir sey yok, en yeni.
        assert_eq!(choose(&base, &[(0, pad(1, 0.0)), (8_000, pad(3, 0.0))]), 1);
    }

    #[test]
    fn tetik_spaminde_cukur_verilir() {
        let base = pad(0, 0.9);
        let later = [(0, pad(0, 0.6)), (8_000, pad(0, 0.2)), (16_000, pad(0, 0.5)), (24_000, pad(0, 0.9))];
        assert_eq!(choose(&base, &later), 1);
    }

    #[test]
    fn tetik_hafif_titremesi_kenar_degil() {
        let base = pad(0, 0.9);
        let later = [(0, pad(0, 0.8)), (8_000, pad(0, 0.9))];
        assert_eq!(choose(&base, &later), 1);
    }

    #[test]
    fn cok_eski_basis_tekrar_oynatilmaz() {
        let base = pad(0, 0.0);
        assert_eq!(choose(&base, &[(0, pad(1, 0.0)), (200_000, pad(0, 0.0))]), 1);
    }

    #[test]
    fn tetik_basip_birakma_tepe_verilir() {
        let base = pad(0, 0.0);
        let later = [(0, pad(0, 0.5)), (8_000, pad(0, 1.0)), (16_000, pad(0, 0.3)), (24_000, pad(0, 0.0))];
        assert_eq!(choose(&base, &later), 1);
    }
}
