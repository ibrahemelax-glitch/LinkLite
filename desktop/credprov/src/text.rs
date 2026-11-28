// SPDX-License-Identifier: GPL-3.0-or-later
//! What the lock screen tile says, in the languages NectarLink speaks. LogonUI
//! can't read the app's translation files, so the few strings live here.

/// One of the tile's messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Text {
    /// The tile's title.
    Title,
    /// Under the title, before anything happens.
    Hint,
    /// The button.
    Unlock,
    /// The phone's owner said no, or didn't answer in time.
    Declined,
    /// This user isn't set up (or must set it up again).
    NotEnrolled,
    /// The phone isn't connected.
    PhoneAway,
    /// Too many failed tries.
    LockedOut,
    /// NectarLink isn't running in this session.
    NotRunning,
    /// Windows refused the password it got.
    Rejected,
    /// Anything else.
    Failed,
    /// Nobody has typed the password since a restart (or since NectarLink started).
    PasswordFirst,
}

/// The language to show: the primary language ID Windows reports.
pub fn get(text: Text, primary_language: u16) -> &'static str {
    let i = text as usize;
    let table: &[&str; 11] = match primary_language {
        0x01 => &AR,
        _ => &EN,
    };
    table[i]
}

const EN: [&str; 11] = [
    "Unlock with phone",
    "Confirm with your fingerprint on your phone.",
    "Unlock",
    "Not confirmed on the phone.",
    "This account isn't set up to unlock with a phone. Turn it on in LinkLite on this PC.",
    "Your phone isn't connected. Bring it close, on the same network.",
    "Too many tries. Use your password, or try again later.",
    "LinkLite isn't running for this account.",
    "Windows didn't accept the password. If you changed it, set up unlocking again in LinkLite.",
    "Couldn't unlock with the phone. Use your password.",
    "After a restart, use your password once. Then you can unlock with your phone.",
];
const AR: [&str; 11] = [
    "فتح القفل بالهاتف",
    "أكّد ببصمة إصبعك على هاتفك.",
    "فتح القفل",
    "لم يتم التأكيد على الهاتف.",
    "هذا الحساب غير مُعدّ لفتح القفل بالهاتف. فعّله من LinkLite على هذا الكمبيوتر.",
    "هاتفك غير متصل. قرّبه على نفس الشبكة.",
    "محاولات كثيرة جداً. استخدم كلمة المرور أو حاول لاحقاً.",
    "تطبيق LinkLite لا يعمل لهذا الحساب.",
    "لم يقبل Windows كلمة المرور. إذا غيّرتها، أعد إعداد فتح القفل في LinkLite.",
    "تعذر فتح القفل بالهاتف. استخدم كلمة المرور.",
    "بعد إعادة التشغيل، استخدم كلمة المرور مرة واحدة ثم يمكنك فتح القفل بالهاتف.",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_every_text_and_unknown_ones_get_english() {
        for table in [&EN, &AR] {
            assert!(table.iter().all(|s| !s.is_empty() && !s.contains('\u{2014}')));
        }
        assert_eq!(get(Text::Unlock, 0x09), "Unlock");
        assert_eq!(get(Text::Unlock, 0x7f), "Unlock");
        assert_eq!(get(Text::Unlock, 0x01), "فتح القفل");
    }
}
