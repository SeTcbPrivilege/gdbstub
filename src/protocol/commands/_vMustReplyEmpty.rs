use super::prelude::*;

#[derive(Debug)]
pub struct vMustReplyEmpty { }

impl <'a> ParseCommand<'a> for vMustReplyEmpty {
    #[inline(always)]
    fn from_packet(buf: PacketBuf<'a>) -> Option<Self> {
        buf.into_body().is_empty().then_some(vMustReplyEmpty {  })
    }
}