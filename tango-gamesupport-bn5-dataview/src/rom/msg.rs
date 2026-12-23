pub enum Command {
    PrintVar(PrintVarCommand),
    EreaderName(EreaderNameCommand),
    EreaderDescription(EreaderDescriptionCommand),
}

#[bitfield_struct::bitfield(u8)]
#[derive(bytemuck::AnyBitPattern)]
pub struct PrintVarParams {
    #[bits(2)]
    __: u8,
    #[bits(4)]
    pub min_length: u8,
    pub pad_zeros: bool,
    pub pad_left: bool,
}

#[repr(packed, C)]
#[derive(bytemuck::AnyBitPattern, Clone, Copy)]
pub struct PrintVarCommand {
    pub params: PrintVarParams,
    pub buffer: u8,
}
const _: () = assert!(std::mem::size_of::<PrintVarCommand>() == 0x2);
impl tango_gamesupport_common_dataview::msg::CommandBody<Command> for PrintVarCommand {
    fn into_wrapped(self) -> Command {
        Command::PrintVar(self)
    }
}

#[repr(packed, C)]
#[derive(bytemuck::AnyBitPattern, Clone, Copy)]
pub struct EreaderNameCommand {
    pub index: u8,
}
const _: () = assert!(std::mem::size_of::<EreaderNameCommand>() == 0x1);
impl tango_gamesupport_common_dataview::msg::CommandBody<Command> for EreaderNameCommand {
    fn into_wrapped(self) -> Command {
        Command::EreaderName(self)
    }
}

#[repr(packed, C)]
#[derive(bytemuck::AnyBitPattern, Clone, Copy)]
pub struct EreaderDescriptionCommand {
    pub index: u8,
}
const _: () = assert!(std::mem::size_of::<EreaderDescriptionCommand>() == 0x1);
impl tango_gamesupport_common_dataview::msg::CommandBody<Command> for EreaderDescriptionCommand {
    fn into_wrapped(self) -> Command {
        Command::EreaderDescription(self)
    }
}

pub type Parser = tango_gamesupport_common_dataview::msg::Parser<Command>;

pub fn parser(charset: &[&str]) -> Parser {
    tango_gamesupport_common_dataview::msg::Parser::builder()
        .add_stop_rule(b"\xe6")
        .add_charset_rules(charset, 0xe4)
        .add_text_rule(b"\xe9", "\n")
        .add_command_rule::<PrintVarCommand>(b"\xfa\x03")
        .add_command_rule::<EreaderNameCommand>(b"\xff\x00")
        .add_command_rule::<EreaderDescriptionCommand>(b"\xff\x01")
        .add_skip_rule(b"\xe7", 1)
        .add_skip_rule(b"\xe8\x01", 0)
        .add_skip_rule(b"\xe8\x02", 0)
        .add_skip_rule(b"\xe8\x03", 0)
        .add_skip_rule(b"\xe8\x04", 2)
        .add_skip_rule(b"\xe8\x05", 2)
        .add_skip_rule(b"\xe8\x06", 2)
        .add_skip_rule(b"\xee\x00", 2)
        .add_skip_rule(b"\xf1\x00", 1)
        .build()
}
