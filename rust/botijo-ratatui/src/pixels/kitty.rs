use std::{
    fmt::Write,
    hash::{BuildHasher, RandomState},
    sync::{
        LazyLock,
        atomic::{AtomicU32, Ordering},
    },
};

/// The name of a picture in the terminal. The cells that show it say it with
/// their colour and with one of their marks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Id {
    /// Any colour but the first sixteen, which terminals treat in their own way.
    pub(super) color: u8,
    /// Which mark. Never the first one, since many programs use short numbers.
    mark: u8,
}

/// What a cell with a piece of a picture has instead of a letter. Without marks,
/// it shows the piece that comes after the one of the cell before it.
pub(super) const PLACEHOLDER: char = '\u{10EEEE}';
/// The most text that fits in a message.
const LONGEST: usize = 4096;
/// The marks that say which row and which column of the picture a cell shows.
const MARKS: [u32; 297] = [
    0x305, 0x30D, 0x30E, 0x310, 0x312, 0x33D, 0x33E, 0x33F, 0x346, 0x34A, 0x34B, 0x34C, 0x350,
    0x351, 0x352, 0x357, 0x35B, 0x363, 0x364, 0x365, 0x366, 0x367, 0x368, 0x369, 0x36A, 0x36B,
    0x36C, 0x36D, 0x36E, 0x36F, 0x483, 0x484, 0x485, 0x486, 0x487, 0x592, 0x593, 0x594, 0x595,
    0x597, 0x598, 0x599, 0x59C, 0x59D, 0x59E, 0x59F, 0x5A0, 0x5A1, 0x5A8, 0x5A9, 0x5AB, 0x5AC,
    0x5AF, 0x5C4, 0x610, 0x611, 0x612, 0x613, 0x614, 0x615, 0x616, 0x617, 0x657, 0x658, 0x659,
    0x65A, 0x65B, 0x65D, 0x65E, 0x6D6, 0x6D7, 0x6D8, 0x6D9, 0x6DA, 0x6DB, 0x6DC, 0x6DF, 0x6E0,
    0x6E1, 0x6E2, 0x6E4, 0x6E7, 0x6E8, 0x6EB, 0x6EC, 0x730, 0x732, 0x733, 0x735, 0x736, 0x73A,
    0x73D, 0x73F, 0x740, 0x741, 0x743, 0x745, 0x747, 0x749, 0x74A, 0x7EB, 0x7EC, 0x7ED, 0x7EE,
    0x7EF, 0x7F0, 0x7F1, 0x7F3, 0x816, 0x817, 0x818, 0x819, 0x81B, 0x81C, 0x81D, 0x81E, 0x81F,
    0x820, 0x821, 0x822, 0x823, 0x825, 0x826, 0x827, 0x829, 0x82A, 0x82B, 0x82C, 0x82D, 0x951,
    0x953, 0x954, 0xF82, 0xF83, 0xF86, 0xF87, 0x135D, 0x135E, 0x135F, 0x17DD, 0x193A, 0x1A17,
    0x1A75, 0x1A76, 0x1A77, 0x1A78, 0x1A79, 0x1A7A, 0x1A7B, 0x1A7C, 0x1B6B, 0x1B6D, 0x1B6E, 0x1B6F,
    0x1B70, 0x1B71, 0x1B72, 0x1B73, 0x1CD0, 0x1CD1, 0x1CD2, 0x1CDA, 0x1CDB, 0x1CE0, 0x1DC0, 0x1DC1,
    0x1DC3, 0x1DC4, 0x1DC5, 0x1DC6, 0x1DC7, 0x1DC8, 0x1DC9, 0x1DCB, 0x1DCC, 0x1DD1, 0x1DD2, 0x1DD3,
    0x1DD4, 0x1DD5, 0x1DD6, 0x1DD7, 0x1DD8, 0x1DD9, 0x1DDA, 0x1DDB, 0x1DDC, 0x1DDD, 0x1DDE, 0x1DDF,
    0x1DE0, 0x1DE1, 0x1DE2, 0x1DE3, 0x1DE4, 0x1DE5, 0x1DE6, 0x1DFE, 0x20D0, 0x20D1, 0x20D4, 0x20D5,
    0x20D6, 0x20D7, 0x20DB, 0x20DC, 0x20E1, 0x20E7, 0x20E9, 0x20F0, 0x2CEF, 0x2CF0, 0x2CF1, 0x2DE0,
    0x2DE1, 0x2DE2, 0x2DE3, 0x2DE4, 0x2DE5, 0x2DE6, 0x2DE7, 0x2DE8, 0x2DE9, 0x2DEA, 0x2DEB, 0x2DEC,
    0x2DED, 0x2DEE, 0x2DEF, 0x2DF0, 0x2DF1, 0x2DF2, 0x2DF3, 0x2DF4, 0x2DF5, 0x2DF6, 0x2DF7, 0x2DF8,
    0x2DF9, 0x2DFA, 0x2DFB, 0x2DFC, 0x2DFD, 0x2DFE, 0x2DFF, 0xA66F, 0xA67C, 0xA67D, 0xA6F0, 0xA6F1,
    0xA8E0, 0xA8E1, 0xA8E2, 0xA8E3, 0xA8E4, 0xA8E5, 0xA8E6, 0xA8E7, 0xA8E8, 0xA8E9, 0xA8EA, 0xA8EB,
    0xA8EC, 0xA8ED, 0xA8EE, 0xA8EF, 0xA8F0, 0xA8F1, 0xAAB0, 0xAAB2, 0xAAB3, 0xAAB7, 0xAAB8, 0xAABE,
    0xAABF, 0xAAC1, 0xFE20, 0xFE21, 0xFE22, 0xFE23, 0xFE24, 0xFE25, 0xFE26, 0x10A0F, 0x10A38,
    0x1D185, 0x1D186, 0x1D187, 0x1D188, 0x1D189, 0x1D1AA, 0x1D1AB, 0x1D1AC, 0x1D1AD, 0x1D242,
    0x1D243, 0x1D244,
];
/// The most rows and columns that a picture can have.
pub(super) const MOST: u16 = MARKS.len() as u16;

fn mark(number: u16) -> Option<char> {
    MARKS.get(usize::from(number)).copied().and_then(char::from_u32)
}

impl Id {
    /// One that no other picture has, be it from this program or, most likely,
    /// from another one in the same terminal.
    pub(super) fn new() -> Self {
        static NEXT: LazyLock<AtomicU32> =
            LazyLock::new(|| AtomicU32::new(RandomState::new().hash_one(0) as u32));

        let number = NEXT.fetch_add(1, Ordering::Relaxed);

        Self { color: 16 + (number % 240) as u8, mark: 1 + (number / 240 % 255) as u8 }
    }

    fn number(self) -> u32 {
        u32::from(self.mark) << 24 | u32::from(self.color)
    }

    /// What to write in the cell that shows a piece of this picture.
    pub(super) fn symbol(self, row: u16, column: u16) -> String {
        let marks = [row, column, self.mark.into()].into_iter().filter_map(mark);

        [PLACEHOLDER].into_iter().chain(marks).collect()
    }
}

fn base64(bytes: &[u8]) -> String {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

    let mut text = String::with_capacity(bytes.len().div_ceil(3) * 4);

    for group in bytes.chunks(3) {
        let byte = |at: usize| u32::from(group.get(at).copied().unwrap_or(0));
        let bits = byte(0) << 16 | byte(1) << 8 | byte(2);
        let letter = |at: usize| char::from(LETTERS[(bits >> (18 - 6 * at) & 63) as usize]);

        text.extend((0..4).map(|at| if at <= group.len() { letter(at) } else { '=' }));
    }

    text
}

/// Sends a picture that takes that many columns and rows. Returns what to write
/// to the terminal and whether it is a single message, which is when a picture
/// takes the place of another one all at once. In tmux, each message has to be
/// wrapped for the terminal around it.
pub(super) fn message(id: Id, [columns, rows]: [u16; 2], png: &[u8], tmux: bool) -> (String, bool) {
    let data = base64(png);
    let pieces = data.as_bytes().chunks(LONGEST);
    let count = pieces.len();
    let mut text = String::with_capacity(data.len() + count * 64);
    let [start, end] =
        if tmux { ["\x1bPtmux;\x1b\x1b_G", "\x1b\x1b\\\x1b\\"] } else { ["\x1b_G", "\x1b\\"] };

    for (at, piece) in pieces.enumerate() {
        let more = u8::from(at + 1 < count);

        text += start;

        // Writing to a text never fails.
        let _ = if at == 0 {
            let id = id.number();

            // It always takes the same place, `p`. Without it, some terminals would
            // keep the first size of the picture, and one more place for each frame.
            write!(text, "a=T,U=1,i={id},p=1,c={columns},r={rows},f=100,q=2,m={more};")
        } else {
            write!(text, "q=2,m={more};")
        };

        text.extend(piece.iter().copied().map(char::from));
        text += end;
    }

    (text, count <= 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: Id = Id { color: 42, mark: 7 };

    #[test]
    fn should_write_bytes_as_text() {
        for (bytes, text) in
            [("", ""), ("M", "TQ=="), ("Ma", "TWE="), ("Man", "TWFu"), ("Many", "TWFueQ==")]
        {
            assert_eq!(base64(bytes.as_bytes()), text);
        }
    }

    #[test]
    fn should_say_which_piece_each_cell_shows() {
        // The first marks of the table stand for 0, 1 and 2, and the eighth for 7.
        assert_eq!(ID.symbol(0, 2), "\u{10EEEE}\u{305}\u{30E}\u{33F}");
        assert_eq!(ID.symbol(1, 0), "\u{10EEEE}\u{30D}\u{305}\u{33F}");
        assert_eq!(mark(MOST - 1), Some('\u{1D244}'));
        assert_eq!(mark(MOST), None);
    }

    #[test]
    fn should_give_each_picture_its_own_name() {
        let ids: Vec<u32> = (0..1000).map(|_| Id::new().number()).collect();
        let mut distinct = ids.clone();

        distinct.sort_unstable();
        distinct.dedup();

        assert_eq!(distinct.len(), ids.len());
        assert!(ids.iter().all(|id| id & 0xFF >= 16 && id >> 24 > 0 && id & 0xFF_FF00 == 0));
    }

    #[test]
    fn should_send_a_small_picture_in_one_message() {
        let (text, is_whole) = message(ID, [8, 4], b"Man", false);

        assert!(is_whole);
        assert_eq!(text, "\x1b_Ga=T,U=1,i=117440554,p=1,c=8,r=4,f=100,q=2,m=0;TWFu\x1b\\");
    }

    #[test]
    fn should_split_a_large_picture() {
        let (text, is_whole) = message(ID, [8, 4], &[0; 7000], false);
        let pieces: Vec<&str> = text.split("\x1b\\").filter(|piece| !piece.is_empty()).collect();
        let lengths: Vec<usize> =
            pieces.iter().filter_map(|piece| piece.split(';').nth(1)).map(str::len).collect();

        assert!(!is_whole);
        assert_eq!(lengths, [4096, 4096, 1144]);
        assert!(pieces[0].contains("m=1;") && pieces[1].contains("m=1;"));
        assert!(pieces[2].starts_with("\x1b_Gq=2,m=0;"));
    }

    #[test]
    fn should_wrap_every_message_for_tmux() {
        let (text, _) = message(ID, [8, 4], &[0; 4000], true);

        assert_eq!(text.matches("\x1bPtmux;\x1b\x1b_G").count(), 2);
        assert_eq!(text.matches("\x1b\x1b\\\x1b\\").count(), 2);
    }
}
