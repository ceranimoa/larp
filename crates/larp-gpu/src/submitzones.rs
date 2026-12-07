//! The submit path's zones in the profiler (builds that are its client,
//! `larp_tracy::ON`; nothing otherwise): the title's queue calls and
//! present, the frame event wait, the layer's places around a submission
//! ([`enter`]), the stages of a submission one after another inside it
//! ([`submission`], [`to`]), and the waits and host calls inside those
//! ([`within`], [`host`]).
//!
//! A place entered is a zone until its guard goes; a stage is a zone from
//! its [`to`] until the next one or the end of the place it is in. A place
//! entered inside a stage is a zone inside the stage's, its own stages end
//! with it, and the stage goes on after it: zones end in the order they
//! began.
//! A reader of the trace finds the frames by "the title's present".

use std::cell::RefCell;
use larp_tracy::Zone;

/// A place or stage that has a zone.
#[derive(Clone, Copy)]
pub(crate) enum Place {
    // `Host::submit`, stage by stage.
    /// Waiting for the submission lock.
    Lock,
    /// `plan_card_order`.
    Plan,
    /// `late_blocked` and the settle or wait it asks for.
    Blocked,
    /// The sweep, with the settle made for it.
    Sweep,
    /// `make_waiting`, `shadow::preparing`.
    Begin,
    /// The one write-watch asking, its rechecks and the settles they ask for.
    AskOnce,
    /// `run_deferred` of each list (with its planned fills' wait).
    Steps,
    /// `prelude` of each list.
    Preludes,
    /// `Batch::flush`.
    Flush,
    /// `ask_once_end`, `take_snapshots`, the settle for card results.
    Snapshots,
    PiecesSend,
    TextureSend,
    SmallSend,
    CardBefore,
    /// The host's `ExecuteCommandLists` of the lists, its `Signal`, the
    /// card clock's signal.
    Execute,
    /// After the send: the ranges the flight declares, until the return.
    After,
    /// A submission that is waited for: from its execute to the return.
    Sync,
    // Outside `Host::submit`.
    /// The title's `ExecuteCommandLists`, outside what is below.
    Queue,
    /// `execute_late` around its submission: joining the line of flights.
    Join,
    /// `execute_late` after the join: the settle or wait it asks for
    /// (fewer than 256 lists in the air; bottom-of-pipe writes).
    Most,
    /// `land`: landed flights' lists reset and kept.
    Land,
    /// `queue::release_held`, outside the submissions it makes.
    Release,
    /// The title's present, outside the above.
    Present,
    /// The title's queue `Signal`.
    Signal,
    /// The title's queue `Wait`.
    Wait,
    /// The frame event wait (`frame::wait`, sleeping to the tick).
    FrameWait,
    /// SAYAC: SmallSend'in parcalari.
    HeapFeed,
    Sparse,
    OpenUses,
    SsOwned,
    SsHeap,
    SsCopy,
    SsRetire,
    SsReadback,
    TxMips,
    TxDrain,
    TxDue,
    TxLinger,
    SsRuns,
    MipRec,
    MipExec,
    MipShow,
    MipRemake,
}

/// A wait or host call inside a place ([`within`]).
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    /// Waiting for flights to land, or for the card.
    Landings,
    /// Waiting for the submission lock outside a submission.
    Lock,
    /// A host call of the layer's own: list resets and closes,
    /// `ExecuteCommandLists`, `UpdateTileMappings`, signals.
    Host,
}

thread_local! {
    /// The zone of the stage this thread is in.
    static STAGE: RefCell<Option<Zone>> = const { RefCell::new(None) };
}

fn of(place: Place) -> Zone {
    use larp_tracy::location as at;
    if !larp_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match place {
        Place::Lock => at!("submit: the submission lock"),
        Place::Plan => at!("submit: plan_card_order"),
        Place::Blocked => at!("submit: late_blocked"),
        Place::Sweep => at!("submit: sweep"),
        Place::Begin => at!("submit: make_waiting"),
        Place::AskOnce => at!("submit: the write-watch asking"),
        Place::Steps => at!("submit: steps (copies, refreshes, fills)"),
        Place::Preludes => at!("submit: preludes"),
        Place::Flush => at!("submit: flushes"),
        Place::Snapshots => at!("submit: snapshots"),
        Place::PiecesSend => at!("submit: pieces_send"),
        Place::TextureSend => at!("submit: texture_send"),
        Place::SmallSend => at!("submit: small_send"),
        Place::CardBefore => at!("submit: card_before"),
        Place::Execute => at!("submit: execute and signal"),
        Place::After => at!("submit: after the send"),
        Place::Sync => at!("submit: waited-for submission"),
        Place::Queue => at!("the title's ExecuteCommandLists"),
        Place::Join => at!("execute_late: join the line"),
        Place::Most => at!("execute_late: the wait under 256 lists"),
        Place::Land => at!("land: lists reset"),
        Place::Release => at!("release_held"),
        Place::Present => at!("the title's present"),
        Place::Signal => at!("the title's queue Signal"),
        Place::Wait => at!("the title's queue Wait"),
        Place::FrameWait => at!("frame event wait"),
        Place::HeapFeed => at!("submit: heapfeed send"),
        Place::Sparse => at!("submit: sparse send"),
        Place::OpenUses => at!("submit: open uses"),
        Place::SsOwned => at!("submit: SsOwned"),
        Place::SsHeap => at!("submit: SsHeap"),
        Place::SsCopy => at!("submit: SsCopy"),
        Place::SsRetire => at!("submit: SsRetire"),
        Place::SsReadback => at!("submit: SsReadback"),
        Place::TxMips => at!("submit: TxMips"),
        Place::TxDrain => at!("submit: TxDrain"),
        Place::TxDue => at!("submit: TxDue"),
        Place::TxLinger => at!("submit: TxLinger"),
        Place::SsRuns => at!("submit: SsRuns"),
        Place::MipRec => at!("submit: MipRec"),
        Place::MipExec => at!("submit: MipExec"),
        Place::MipShow => at!("submit: MipShow"),
        Place::MipRemake => at!("submit: MipRemake"),
    })
}

/// A place's zone and the stage it interrupts, until the guard goes.
#[must_use]
pub(crate) struct Opened {
    zone: Option<Zone>,
    outer: Option<Zone>,
}

/// In `place` until the guard goes.
pub(crate) fn enter(place: Place) -> Opened {
    if !larp_tracy::ON {
        say::enter(place);
        return Opened { zone: None, outer: None };
    }
    let zone = of(place);
    let outer = STAGE.with(|s| s.take());
    Opened { zone: Some(zone), outer }
}

/// `Host::submit` until the guard goes: its first stage is the lock.
pub(crate) fn submission() -> Opened {
    if !larp_tracy::ON {
        say::enter(Place::Lock);
        return Opened { zone: None, outer: None };
    }
    let zone = larp_tracy::zone!("submission");
    let outer = STAGE.with(|s| s.replace(Some(of(Place::Lock))));
    Opened { zone: Some(zone), outer }
}

impl Drop for Opened {
    fn drop(&mut self) {
        if !larp_tracy::ON {
            say::leave();
            return;
        }
        // Its last stage, then itself, then the stage it interrupted
        // goes on: zones end in the order they began.
        drop(STAGE.with(|s| s.take()));
        drop(self.zone.take());
        let outer = self.outer.take();
        STAGE.with(|s| *s.borrow_mut() = outer);
    }
}

/// The next stage of a submission (or the next part of a place).
pub(crate) fn to(place: Place) {
    if !larp_tracy::ON {
        say::to(place);
        return;
    }
    drop(STAGE.with(|s| s.take()));
    let next = of(place);
    STAGE.with(|s| *s.borrow_mut() = Some(next));
}

/// A wait or host call, a zone until it goes.
pub(crate) fn within(kind: Kind) -> Zone {
    use larp_tracy::location as at;
    if !larp_tracy::connected() {
        return Zone::off();
    }
    Zone::at(match kind {
        Kind::Landings => at!("wait: landings or the card"),
        Kind::Lock => at!("wait: the submission lock"),
        Kind::Host => at!("host call"),
    })
}

/// `f`, a host call of the layer's own ([`Kind::Host`]).
pub(crate) fn host<R>(f: impl FnOnce() -> R) -> R {
    let _host = within(Kind::Host);
    f()
}

/// SAYAC (LARP_HAZIRLIK_SAY=1): her yer/asamanin suresi, saniyede bir log'a.
/// Kapaliyken tek OnceLock okumasi.
pub(crate) mod say {
    use super::Place;
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicU64, Ordering};
    const N: usize = Place::MipRemake as usize + 1;
    static US: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
    static MAX: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
    static CNT: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
    static NAMES: [&str; N] = ["Lock","Plan","Blocked","Sweep","Begin","AskOnce","Steps","Preludes","Flush","Snapshots",
        "PiecesSend","TextureSend","SmallSend","CardBefore","Execute","After","Sync","Queue","Join","Most","Land",
        "Release","Present","Signal","Wait","FrameWait","HeapFeed","Sparse","OpenUses","SsOwned","SsHeap","SsCopy","SsRetire","SsReadback","TxMips","TxDrain","TxDue","TxLinger","SsRuns","MipRec","MipExec","MipShow","MipRemake"];
    thread_local! {
        // (su anki yer, baslangic, bu yerde bu girisle birikmis), dis yerler yigini
        static CUR: RefCell<(Option<(usize, std::time::Instant)>, Vec<usize>)> = const { RefCell::new((None, Vec::new())) };
    }
    pub(crate) fn on() -> bool {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| std::env::var("LARP_HAZIRLIK_SAY").as_deref() == Ok("1"))
    }
    fn close(c: &mut Option<(usize, std::time::Instant)>, now: std::time::Instant) -> Option<usize> {
        let (i, t) = c.take()?;
        let us = (now - t).as_micros() as u64;
        US[i].fetch_add(us, Ordering::Relaxed);
        MAX[i].fetch_max(us, Ordering::Relaxed);
        CNT[i].fetch_add(1, Ordering::Relaxed);
        Some(i)
    }
    pub(crate) fn enter(place: Place) {
        if !on() { return; }
        let now = std::time::Instant::now();
        CUR.with(|c| {
            let (cur, stack) = &mut *c.borrow_mut();
            let outer = close(cur, now);
            stack.push(outer.map_or(usize::MAX, |i| i));
            *cur = Some((place as usize, now));
        });
    }
    pub(crate) fn to(place: Place) {
        if !on() { return; }
        let now = std::time::Instant::now();
        CUR.with(|c| {
            let (cur, _) = &mut *c.borrow_mut();
            close(cur, now);
            *cur = Some((place as usize, now));
        });
    }
    pub(crate) fn leave() {
        if !on() { return; }
        let now = std::time::Instant::now();
        CUR.with(|c| {
            let (cur, stack) = &mut *c.borrow_mut();
            close(cur, now);
            if let Some(o) = stack.pop() && o != usize::MAX {
                *cur = Some((o, now));
            }
        });
    }
    /// Kopya sayaclari: [gelen Heap, Object, Taken, Pieces, gonderilen CopyBufferRegion,
    /// ayni hedef+kaynak+kayma ile bosluk<=256 birlesebilir, <=4096, toplam bayt, cagri]
    /// [19]: heap duyurularinda gecen sure ns (kilit + kopya, tum is parcaciklari), [20]: kilit beklemesi ns.
    pub(crate) static KOPYA: [AtomicU64; 21] = [const { AtomicU64::new(0) }; 21];
    /// Kare basina ms (toplam) ve tek seferlik en uzun ms, buyukten kucuge.
    pub(crate) fn report(frames: f64) {
        if !on() { return; }
        let mut v: Vec<(f64, f64, f64, &str)> = (0..N).map(|i| (
            US[i].swap(0, Ordering::Relaxed) as f64 / 1000.0 / frames,
            MAX[i].swap(0, Ordering::Relaxed) as f64 / 1000.0,
            CNT[i].swap(0, Ordering::Relaxed) as f64 / frames,
            NAMES[i])).filter(|x| x.0 >= 0.05).collect();
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        let s: Vec<String> = v.iter().map(|(a, m, c, n)| format!("{n} {a:.2}/{m:.1}/{c:.0}")).collect();
        tracing::info!("HAZIRLIK ms/kare/enuzun/adet: {}", s.join(", "));
        let k: Vec<f64> = KOPYA.iter().map(|c| c.swap(0, Ordering::Relaxed) as f64 / frames).collect();
        tracing::info!(
            "KOPYA kare basina: gelen heap {:.0} object {:.0} taken {:.0} pieces {:.0}; gonderilen {:.0}; bosluk<=256 birlesir {:.0}, <=4096 {:.0}; {:.0} bayt; {:.0} cagri; {:.0} grup; dogrudan {:.0} yazma {:.0} bayt; doku kopyasi: yukleme {:.0} mip {:.0} nesne {:.0}; mip islem {:.0} yeniden yapilan yuva {:.0}; gonderimin kendi hazirladigi doku {:.0} ({:.0} bayt)",
            k[0], k[1], k[2], k[3], k[4], k[5], k[6], k[7], k[8], k[9], k[11], k[10], k[12], k[13], k[14], k[16], k[15], k[17], k[18]
        );
        // HEAP_KILITSIZ: bu araliktaki mod, sonra ab modunda 30 sn'de bir degistir.
        let m = crate::heapfeed::kilitsiz_mod();
        let simdi = crate::heapfeed::KILITSIZ_SIMDI.load(Ordering::Relaxed);
        tracing::info!(
            "HEAP YAZMA kare basina: {:.2} ms (kilit bekleme {:.2} ms), kilitsiz {}",
            k[19] / 1e6,
            k[20] / 1e6,
            match m { 0 => 0, 1 => 1, _ => u8::from(simdi) }
        );
        if m == 2 {
            static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
            let s = T0.get_or_init(std::time::Instant::now).elapsed().as_secs();
            crate::heapfeed::KILITSIZ_SIMDI.store((s / 30) % 2 == 1, Ordering::Relaxed);
        }
    }
}
