//! Packets, and the connection of a player.

use crate::prelude::*;
use std::cell::RefCell;
use std::marker::PhantomData;
use std::rc::Rc;

class! {
    pub Packet(PacketFields): Obj, "com.openrsc.server.net.Packet" [] {
        opcode: i32,
        bytes: Rc<Vec<u8>>,
        at: usize,
    }
    methods {
    }
}

impl Packet {
    pub fn new(opcode: i32, bytes: Vec<u8>) -> Self {
        let this = Self::create();
        this.f().opcode.set(opcode);
        this.f().bytes.set(Rc::new(bytes));
        this
    }
    fn take<const N: usize>(&self) -> [u8; N] {
        let (bytes, at) = (self.f().bytes.get(), self.f().at.get());
        match bytes.get(at..at + N).and_then(|b| b.try_into().ok()) {
            Some(b) => {
                self.f().at.set(at + N);
                b
            }
            None => throw_new("IndexOutOfBoundsException", "the packet is too short"),
        }
    }
    pub fn get_id(&self) -> i32 {
        self.f().opcode.get()
    }
    pub fn get_length(&self) -> i32 {
        self.f().bytes.get().len() as i32
    }
    pub fn bytes(&self) -> Rc<Vec<u8>> {
        self.f().bytes.get()
    }
    pub fn get_readable_bytes(&self) -> i32 {
        (self.f().bytes.get().len() - self.f().at.get()) as i32
    }
    pub fn read_byte(&self) -> i8 {
        i8::from_be_bytes(self.take())
    }
    pub fn read_bytes(&self, count: i32) -> Array<i8> {
        Array::from_vec((0..count).map(|_| self.read_byte()).collect())
    }
    pub fn read_unsigned_byte(&self) -> i32 {
        i32::from(self.read_byte() as u8)
    }
    pub fn read_short(&self) -> i16 {
        i16::from_be_bytes(self.take())
    }
    pub fn read_int(&self) -> i32 {
        i32::from_be_bytes(self.take())
    }
    pub fn read_long(&self) -> i64 {
        i64::from_be_bytes(self.take())
    }
    pub fn read_string(&self) -> Str {
        let mut text = Vec::new();
        while self.get_readable_bytes() > 0 {
            match self.read_byte() {
                10 => break,
                b => text.push(i16::from(b) as u16),
            }
        }
        Str::new_chars(&Array::from_vec(text))
    }
}

class! {
    pub PacketBuilder(PacketBuilderFields): Obj, "com.openrsc.server.net.PacketBuilder" [] {
        opcode: i32,
        out: Rc<RefCell<Vec<u8>>>,
        bit: usize,
    }
    methods {
    }
}

impl PacketBuilder {
    pub fn new() -> Self {
        let this = Self::create();
        this.f().opcode.set(-1);
        this
    }
    fn put(&self, bytes: impl IntoIterator<Item = u8>) -> PacketBuilder {
        self.f().out.get().borrow_mut().extend(bytes);
        self.clone()
    }
    pub fn set_id(&self, opcode: i32) -> PacketBuilder {
        self.f().opcode.set(opcode);
        self.clone()
    }
    pub fn write_byte(&self, value: i32) -> PacketBuilder {
        self.put([value as u8])
    }
    pub fn write_short(&self, value: i32) -> PacketBuilder {
        self.put((value as i16).to_be_bytes())
    }
    pub fn write_int(&self, value: i32) -> PacketBuilder {
        self.put(value.to_be_bytes())
    }
    pub fn write_long(&self, value: i64) -> PacketBuilder {
        self.put(value.to_be_bytes())
    }
    /// One byte if it is below 128, else four with the top bit set.
    pub fn write_unsigned_byte_int(&self, value: i32) -> PacketBuilder {
        let value = value & i32::MAX;
        if value < 128 { self.write_byte(value) } else { self.write_int(i32::MIN + value) }
    }
    pub fn write_bytes(&self, bytes: &Array<i8>) -> PacketBuilder {
        self.put(bytes.each().map(|b| b as u8))
    }
    pub fn write_bytes_3(&self, bytes: &Array<i8>, from: i32, count: i32) -> PacketBuilder {
        self.write_bytes(&Arrays::copy_of_range(bytes, from, from + count))
    }
    pub fn write_non_terminated_string(&self, text: &Str) {
        self.write_bytes(&text.get_bytes());
    }
    pub fn write_appearance_byte(&self, value: i32, client_version: i32) -> PacketBuilder {
        let known = value <= AppearanceId::maximum_animation_sprite(client_version);
        self.write_byte(if known { value } else { AppearanceId::NOTHING.id() })
    }
    pub fn start_bit_access(&self) -> PacketBuilder {
        self.f().bit.set(self.f().out.get().borrow().len() * 8);
        self.clone()
    }
    pub fn write_bits(&self, value: i32, count: i32) -> PacketBuilder {
        if !(1..=32).contains(&count) {
            throw_new("IllegalArgumentException", "Invalid number of bits");
        }
        let (from, count) = (self.f().bit.get(), count as usize);
        let out = self.f().out.get();
        let mut out = out.borrow_mut();
        out.resize((from + count).div_ceil(8), 0);
        for i in 0..count {
            let at = from + i;
            out[at / 8] |= (((value >> (count - 1 - i)) & 1) as u8) << (7 - at % 8);
        }
        self.f().bit.set(from + count);
        self.clone()
    }
    pub fn finish_bit_access(&self) -> PacketBuilder {
        self.clone()
    }
    pub fn to_packet(&self) -> Packet {
        Packet::new(self.f().opcode.get(), self.f().out.get().borrow().clone())
    }
}

class! {
    /// What the server knows about a connection.
    pub ConnectionAttachment(ConnectionAttachmentFields): Obj, "com.openrsc.server.net.ConnectionAttachment" [] {
        player: Shared<Player>,
        is_long_session_id: Shared<bool>,
    }
    methods {
    }
}

impl ConnectionAttachment {
    /// Whose connection it is, once they are in the game.
    pub fn player(&self) -> Player {
        self.f().player.get().get()
    }
}

pub struct RSCConnectionHandler;
#[allow(non_snake_case)]
impl RSCConnectionHandler {
    pub fn attachment() -> &'static Field<AttributeKey<ConnectionAttachment>> {
        static_field!(AttributeKey<ConnectionAttachment> = AttributeKey(PhantomData))
    }
}

pub struct AttributeKey<T>(PhantomData<T>);
impl<T> Clone for AttributeKey<T> {
    fn clone(&self) -> Self {
        AttributeKey(PhantomData)
    }
}
impl<T> AttributeKey<T> {
    pub fn value_of(_: &Str) -> Self {
        AttributeKey(PhantomData)
    }
}

class! {
    /// A connection. Whoever has the socket takes what is to be sent from here after each tick.
    pub Channel(ChannelFields): Obj, "io.netty.channel.Channel" [] {
        server: Server,
        address: Str,
        attached: Shared<ConnectionAttachment>,
        out: Rc<RefCell<Vec<Packet>>>,
        closed: bool,
    }
    methods {
    }
}

impl Channel {
    /// Somebody connects.
    pub fn new(server: &Server, address: &Str) -> Self {
        let this = Self::create();
        this.f().server.set(server.clone());
        this.f().address.set(address.clone());
        this.f().attached.set(Shared::new_object(&ConnectionAttachment::create()));
        let filter = server.get_packet_filter();
        if !filter.should_allow_connection(&this, address, false) {
            let minutes = server.get_config().f().network_flood_ip_ban_minutes.get();
            filter.ip_ban_host(address, System::current_time_millis() + i64::from(minutes * 60 * 1000), &s("not should allow connection"));
            this.close();
        }
        this
    }
    pub fn attached(&self) -> ConnectionAttachment {
        self.f().attached.get().get()
    }
    pub fn has_attr(&self, _: &AttributeKey<ConnectionAttachment>) -> bool {
        true
    }
    pub fn attr(&self, _: &AttributeKey<ConnectionAttachment>) -> Shared<ConnectionAttachment> {
        self.f().attached.get()
    }
    pub fn is_open(&self) -> bool {
        !self.f().closed.get()
    }
    pub fn is_active(&self) -> bool {
        self.is_open()
    }
    pub fn is_writable(&self) -> bool {
        self.is_open()
    }
    /// Ends the connection. Its player leaves once they may.
    pub fn close(&self) {
        if !self.is_open() {
            return;
        }
        self.f().closed.set(true);
        self.f().server.get().get_packet_filter().remove_connection(&self.f().address.get(), self);
        let attached = self.attached();
        if !attached.is_null() && !attached.player().is_null() {
            attached.player().unregister(UnregisterForcefulness::WAIT_UNTIL_COMBAT_ENDS, &s("Channel closed"));
        }
    }
    /// A packet from the client of somebody who is in the game.
    pub fn received(&self, packet: &Packet) {
        let attached = self.attached();
        if !self.is_open() || attached.is_null() || attached.player().is_null() {
            return;
        }
        let player = attached.player();
        if self.f().server.get().get_packet_filter().should_allow_packet(self, true) {
            player.add_to_packet_queue(packet);
        } else {
            self.close();
        }
    }
    pub fn write_and_flush(&self, packet: &Object) -> Written {
        if self.is_open() {
            self.f().out.get().borrow_mut().push(packet.cast());
        }
        Written(self.clone())
    }
    /// What was sent since the last time.
    pub fn sent(&self) -> Vec<Packet> {
        self.f().out.get().take()
    }
    pub fn remote_address(&self) -> Object {
        InetSocketAddress::to(&self.f().address.get()).obj()
    }
}

pub struct Written(Channel);
pub struct ChannelFutureListener;
impl ChannelFutureListener {
    pub const CLOSE: ChannelFutureListener = ChannelFutureListener;
}
impl Written {
    pub fn add_listener(&self, _: &ChannelFutureListener) {
        self.0.close();
    }
}

class! {
    pub InetSocketAddress(InetSocketAddressFields): Obj, "java.net.InetSocketAddress" [] {
        host: Str,
    }
    methods {
    }
}
impl InetSocketAddress {
    fn to(host: &Str) -> Self {
        let this = Self::create();
        this.f().host.set(host.clone());
        this
    }
    pub fn get_address(&self) -> InetSocketAddress {
        self.clone()
    }
    pub fn get_host_address(&self) -> Str {
        self.f().host.get()
    }
}

interface! { pub PayloadParser "com.openrsc.server.net.rsc.parsers.PayloadParser" [] }
impl PayloadParser {
    pub fn parse(&self, packet: &Packet, player: &Player) -> AbstractStruct {
        Payload203Parser::of(self).parse(packet, player)
    }
}
interface! { pub PayloadGenerator "com.openrsc.server.net.rsc.generators.PayloadGenerator" [] }
impl PayloadGenerator {
    pub fn generate(&self, payload: &AbstractStruct, player: &Player) -> Packet {
        Payload203Generator::of(self).generate(payload, player)
    }
}

/// Lets the handler for a packet do its work. False if it failed.
pub fn process_payload(payload: &AbstractStruct, player: &Player) -> bool {
    let opcode: OpcodeIn = payload.get_opcode().cast();
    let handler = PayloadProcessorManager::get(opcode);
    if handler.is_null() {
        return false;
    }
    let result = attempt(|| {
        PayloadProcessorManager::check_if_should_cancel_menu(player, opcode);
        handler.process_abstractstruct_player(payload, player);
    });
    if let Err(e) = &result {
        report(opcode.name_of().str(), e);
    }
    result.is_ok()
}

pub fn to_hex(bytes: &Array<i8>) -> Str {
    Str::from(bytes.each().map(|b| format!("{:02x}", b as u8)).collect::<String>())
}

/// Keeps an address out until then: -1 is for good, 0 is no longer. The original also writes those for good to a file.
pub fn ip_ban(filter: &RSCPacketFilter, address: &Str, until: i64) {
    if filter.is_host_admin(address) || address.str() == "127.0.0.1" {
        return;
    }
    if until == 0 {
        filter.f().ip_bans.get().remove(address);
    } else {
        filter.f().ip_bans.get().put(address, &Some(until));
    }
}
