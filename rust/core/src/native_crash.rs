//! Native tombstone summaries: signal, the crashing thread's top frames and the abort text.
//!
//! Android 12+ hands out AOSP debuggerd's protobuf tombstone. Only the signal, library file
//! names and function names are kept: no paths, addresses or memory. A malformed tombstone
//! returns `None` so the caller can keep its Java parser as fallback.

pub const MAX_FRAMES: usize = 8;
pub const MAX_ABORT: usize = 300;
pub const MAX_FUNCTION: usize = 60;

/// e.g. `sig=SIGSEGV/SEGV_MAPERR frames=libmpv.so!render;libc.so!memcpy`.
pub fn summarize(data: &[u8]) -> Option<String> {
    let mut tombstone = Reader::new(data);
    let mut tid = -1i64;
    let mut signal = String::new();
    let mut code = String::new();
    let mut abort = String::new();
    let mut threads: Vec<Vec<u8>> = Vec::new();
    while tombstone.more() {
        let key = tombstone.varint()? as u32;
        let field = key >> 3;
        let kind = key & 7;
        match (field, kind) {
            (6, 0) => tid = tombstone.varint()? as i64,
            (10, 2) => {
                let mut info = tombstone.message()?;
                while info.more() {
                    let k = info.varint()? as u32;
                    match (k >> 3, k & 7) {
                        (2, 2) => signal = info.string()?,
                        (4, 2) => code = info.string()?,
                        (_, type_) => info.skip(type_)?,
                    }
                }
            }
            (14, 2) => abort = tombstone.string()?,
            (16, 2) => threads.push(tombstone.bytes()?),
            (_, type_) => tombstone.skip(type_)?,
        }
    }
    let mut frames: Vec<String> = Vec::new();
    for entry in &threads {
        let mut map = Reader::new(entry);
        let mut id = -1i64;
        let mut thread: Option<Vec<u8>> = None;
        while map.more() {
            let k = map.varint()? as u32;
            match (k >> 3, k & 7) {
                (1, 0) => id = map.varint()? as i64,
                (2, 2) => thread = Some(map.bytes()?),
                (_, type_) => map.skip(type_)?,
            }
        }
        let Some(thread) = thread else { continue };
        if id != tid {
            continue;
        }
        let mut body = Reader::new(&thread);
        while body.more() && frames.len() < MAX_FRAMES {
            let k = body.varint()? as u32;
            match (k >> 3, k & 7) {
                (4, 2) => frames.push(frame(body.message()?)?),
                (_, type_) => body.skip(type_)?,
            }
        }
    }
    let mut text = format!("sig={}", if signal.is_empty() { "?" } else { &signal });
    if !code.is_empty() {
        text.push('/');
        text.push_str(&code);
    }
    if !frames.is_empty() {
        text.push_str(" frames=");
        text.push_str(&frames.join(";"));
    }
    let said = abort.split_whitespace().collect::<Vec<_>>().join(" ");
    if !said.is_empty() {
        text.push_str(" abort=");
        text.extend(said.chars().take(MAX_ABORT));
    }
    Some(text)
}

fn frame(mut frame: Reader) -> Option<String> {
    let mut function = String::new();
    let mut file = String::new();
    while frame.more() {
        let k = frame.varint()? as u32;
        match (k >> 3, k & 7) {
            (4, 2) => function = frame.string()?,
            (6, 2) => file = frame.string()?,
            (_, type_) => frame.skip(type_)?,
        }
    }
    let name = file.rsplit('/').next().unwrap_or("");
    let function: String = function.chars().take(MAX_FUNCTION).collect();
    Some(format!(
        "{}{}",
        if name.is_empty() { "?" } else { name },
        if function.is_empty() {
            String::new()
        } else {
            format!("!{function}")
        }
    ))
}

struct Reader<'a> {
    data: &'a [u8],
    position: usize,
    end: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            position: 0,
            end: data.len(),
        }
    }

    fn child(data: &'a [u8], start: usize, end: usize) -> Self {
        Self {
            data,
            position: start,
            end,
        }
    }

    fn more(&self) -> bool {
        self.position < self.end
    }

    fn varint(&mut self) -> Option<u64> {
        let mut value = 0u64;
        for shift in (0..64).step_by(7) {
            if self.position >= self.end {
                return None;
            }
            let byte = *self.data.get(self.position)?;
            self.position += 1;
            value |= u64::from(byte & 0x7F) << shift;
            if byte & 0x80 == 0 {
                return Some(value);
            }
        }
        None
    }

    fn length(&mut self) -> Option<usize> {
        let length = self.varint()?;
        if self.position > self.end {
            return None;
        }
        if length > (self.end - self.position) as u64 {
            return None;
        }
        Some(length as usize)
    }

    fn bytes(&mut self) -> Option<Vec<u8>> {
        let length = self.length()?;
        let start = self.position;
        self.position += length;
        Some(self.data[start..self.position].to_vec())
    }

    fn message(&mut self) -> Option<Reader<'a>> {
        let length = self.length()?;
        let start = self.position;
        self.position += length;
        Some(Reader::child(self.data, start, start + length))
    }

    fn string(&mut self) -> Option<String> {
        Some(String::from_utf8_lossy(&self.bytes()?).into_owned())
    }

    fn skip(&mut self, kind: u32) -> Option<()> {
        match kind {
            0 => {
                self.varint()?;
            }
            1 => self.position = self.position.checked_add(8)?,
            2 => {
                let length = self.length()?;
                self.position = self.position.checked_add(length)?;
            }
            5 => self.position = self.position.checked_add(4)?,
            _ => return None,
        }
        if self.position > self.end {
            return None;
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn varint(out: &mut Vec<u8>, mut value: u64) {
        while value & !0x7F != 0 {
            out.push(((value & 0x7F) | 0x80) as u8);
            value >>= 7;
        }
        out.push(value as u8);
    }

    fn varint_field(number: u32, value: u64) -> Vec<u8> {
        let mut out = Vec::new();
        varint(&mut out, u64::from(number << 3));
        varint(&mut out, value);
        out
    }

    fn field(number: u32, value: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        varint(&mut out, u64::from(number << 3 | 2));
        varint(&mut out, value.len() as u64);
        out.extend_from_slice(value);
        out
    }

    fn text_field(number: u32, value: &str) -> Vec<u8> {
        field(number, value.as_bytes())
    }

    fn message(fields: &[Vec<u8>]) -> Vec<u8> {
        fields.iter().flatten().copied().collect()
    }

    #[test]
    fn keeps_signal_and_crashing_thread_frames_only() {
        let signal = message(&[text_field(2, "SIGSEGV"), text_field(4, "SEGV_MAPERR")]);
        let crashing = message(&[
            varint_field(1, 42),
            field(
                2,
                &message(&[
                    field(
                        4,
                        &message(&[
                            varint_field(1, 4096),
                            text_field(4, "mpv_render"),
                            text_field(6, "/data/app/~~x/com.yingshi.player-y/lib/arm64/libmpv.so"),
                            text_field(8, "0123abcd"),
                        ]),
                    ),
                    field(
                        4,
                        &message(&[text_field(
                            6,
                            "/apex/com.android.runtime/lib64/bionic/libc.so",
                        )]),
                    ),
                ]),
            ),
        ]);
        let other = message(&[
            varint_field(1, 7),
            field(
                2,
                &message(&[field(
                    4,
                    &message(&[text_field(4, "idle"), text_field(6, "libother.so")]),
                )]),
            ),
        ]);
        let tombstone = message(&[
            varint_field(1, 3),
            text_field(2, "OnePlus/device:14/user/release-keys"),
            varint_field(6, 42),
            text_field(9, "com.yingshi.player"),
            field(10, &signal),
            text_field(14, "check failed"),
            field(16, &other),
            field(16, &crashing),
            field(17, &message(&[text_field(1, "/system/lib64/libc.so")])),
        ]);
        assert_eq!(
            summarize(&tombstone).unwrap(),
            "sig=SIGSEGV/SEGV_MAPERR frames=libmpv.so!mpv_render;libc.so abort=check failed"
        );
    }

    #[test]
    fn a_jni_abort_keeps_the_method_it_was_called_from() {
        let abort = "JNI DETECTED ERROR IN APPLICATION: obj == null\n    in call to CallObjectMethod\n    from java.lang.Object com.example.Guard.call(java.lang.Object[])";
        let tombstone = message(&[
            varint_field(6, 42),
            field(10, &message(&[text_field(2, "SIGABRT")])),
            text_field(14, abort),
        ]);
        assert_eq!(
            summarize(&tombstone).unwrap(),
            "sig=SIGABRT abort=JNI DETECTED ERROR IN APPLICATION: obj == null in call to CallObjectMethod from java.lang.Object com.example.Guard.call(java.lang.Object[])"
        );
        let endless = message(&[
            varint_field(6, 42),
            field(10, &message(&[text_field(2, "SIGABRT")])),
            text_field(14, &"x".repeat(5000)),
        ]);
        assert_eq!(
            summarize(&endless).unwrap().chars().count(),
            "sig=SIGABRT abort=".len() + 300
        );
    }

    #[test]
    fn empty_or_broken_tombstones_say_little() {
        assert_eq!(summarize(&[]).unwrap(), "sig=?");
        assert!(summarize(&[0x0A, 0xFF]).is_none());
    }

    #[test]
    fn only_eight_frames_are_kept() {
        let frames: Vec<Vec<u8>> = (0..12)
            .map(|i| {
                field(
                    4,
                    &message(&[text_field(4, &format!("f{i}")), text_field(6, "libx.so")]),
                )
            })
            .collect();
        let crashing = message(&[varint_field(1, 1), field(2, &message(&frames))]);
        let tombstone = message(&[
            varint_field(6, 1),
            field(10, &message(&[text_field(2, "SIGILL")])),
            field(16, &crashing),
        ]);
        let out = summarize(&tombstone).unwrap();
        assert!(out.contains("f7"));
        assert!(!out.contains("f8"));
    }

    #[test]
    fn long_function_names_are_cut_at_sixty_chars() {
        let name = "f".repeat(80);
        let crashing = message(&[
            varint_field(1, 1),
            field(
                2,
                &message(&[field(
                    4,
                    &message(&[text_field(4, &name), text_field(6, "libx.so")]),
                )]),
            ),
        ]);
        let tombstone = message(&[
            varint_field(6, 1),
            field(10, &message(&[text_field(2, "SIGILL")])),
            field(16, &crashing),
        ]);
        assert_eq!(
            summarize(&tombstone).unwrap(),
            format!("sig=SIGILL frames=libx.so!{}", "f".repeat(60))
        );
    }
}
