//! `ble_task`: the `trouble-host` GATT peripheral (plan.md §3.5).
//!
//! One central at a time, encryption on every characteristic, and one stored
//! bond: pairing is open only while none is stored.

use core::cell::{Cell, RefCell};

use bt_hci::controller::ExternalController;
use defmt::{info, warn};
use embassy_futures::join::join;
use embassy_futures::select::{Either, select};
use embassy_futures::yield_now;
use embassy_sync::blocking_mutex::Mutex;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Timer, with_timeout};
use esp_radio::ble::controller::BleConnector;
use heapless::Vec;
use shirotaru_firmware::gateway::{FrameBuf, GatewayCore};
use shirotaru_fw_logic::store::BondRecord;
use shirotaru_proto::{
    CHAR_ACK_UUID, CHAR_COMMAND_UUID, CHAR_CONFIG_UUID, CHAR_CONTROL_UUID, CHAR_DEVICE_INFO_UUID,
    CHAR_TELEMETRY_UUID, MAX_FRAME_LEN, SERVICE_UUID,
};
use trouble_host::prelude::*;

use super::gateway::{BATTERY_NOW, Core};
use super::shared::now_us;
use super::storage::Storage;

type Frame = Vec<u8, MAX_FRAME_LEN>;
type Radio = ExternalController<BleConnector<'static>, 4>;
type Packets = DefaultPacketPool;

#[gatt_server(connections_max = 1)]
struct Server {
    stick: StickService,
}

#[gatt_service(uuid = SERVICE_UUID)]
struct StickService {
    #[characteristic(uuid = CHAR_DEVICE_INFO_UUID, read, notify, permissions(encrypted))]
    device_info: Frame,
    #[characteristic(uuid = CHAR_TELEMETRY_UUID, notify, permissions(encrypted))]
    telemetry: Frame,
    #[characteristic(uuid = CHAR_CONTROL_UUID, indicate, permissions(encrypted))]
    control: Frame,
    #[characteristic(uuid = CHAR_ACK_UUID, write_without_response, permissions(encrypted))]
    ack: Frame,
    #[characteristic(uuid = CHAR_COMMAND_UUID, write, permissions(encrypted))]
    command: Frame,
    #[characteristic(uuid = CHAR_CONFIG_UUID, read, notify, permissions(encrypted))]
    config: Frame,
}

/// Set once the stick is going to sleep: no further advertising.
static SLEEPING: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static CONNECTED: Mutex<CriticalSectionRawMutex, Cell<bool>> = Mutex::new(Cell::new(false));
static SLEEP_NOTICE: Signal<CriticalSectionRawMutex, ()> = Signal::new();
static NOTICE_DONE: Signal<CriticalSectionRawMutex, ()> = Signal::new();

/// Indicates `PowerNotice` to a connected app, waiting at most `limit`.
pub async fn announce_sleep(limit: Duration) {
    SLEEPING.signal(());
    if CONNECTED.lock(Cell::get) {
        SLEEP_NOTICE.signal(());
        if with_timeout(limit, NOTICE_DONE.wait()).await.is_err() {
            warn!("PowerNotice was not confirmed");
        }
    }
}

fn bond_record(bond: &BondInformation) -> BondRecord {
    BondRecord {
        addr: bond.identity.addr.addr.into_inner(),
        addr_kind: bond.identity.addr.kind.into_inner(),
        irk: bond.identity.irk.map(|irk| irk.0.get().to_le_bytes()),
        ltk: bond.ltk.0.to_le_bytes(),
        security_level: match bond.security_level {
            SecurityLevel::NoEncryption => 0,
            SecurityLevel::Encrypted => 1,
            SecurityLevel::EncryptedAuthenticated => 2,
        },
        is_bonded: bond.is_bonded,
    }
}

fn bond_information(record: &BondRecord) -> BondInformation {
    BondInformation {
        ltk: LongTermKey::from_le_bytes(record.ltk),
        identity: Identity {
            addr: Address {
                kind: AddrKind::new(record.addr_kind),
                addr: BdAddr::new(record.addr),
            },
            irk: record.irk.and_then(IdentityResolvingKey::from_le_bytes),
        },
        is_bonded: record.is_bonded,
        security_level: match record.security_level {
            2 => SecurityLevel::EncryptedAuthenticated,
            1 => SecurityLevel::Encrypted,
            _ => SecurityLevel::NoEncryption,
        },
    }
}

/// A static random address derived from the MAC, so that a bonded phone finds
/// the stick again after every boot.
fn static_address(mac: [u8; 6]) -> Address {
    let mut bytes = mac;
    bytes.reverse(); // BLE addresses are little-endian.
    bytes[5] |= 0xC0;
    Address::random(bytes)
}

/// Everything a connection needs.
struct Context<'a, 'resources, 'values> {
    stack: &'a Stack<'resources, Radio, Packets>,
    server: &'a Server<'values>,
    core: &'static Core,
    storage: &'static RefCell<Storage>,
    pairing_enabled: bool,
}

#[embassy_executor::task]
pub async fn ble_task(
    connector: BleConnector<'static>,
    core: &'static Core,
    storage: &'static RefCell<Storage>,
    name: heapless::String<16>,
    mac: [u8; 6],
    pairing_enabled: bool,
) {
    let controller: Radio = ExternalController::new(connector);
    // One connection; two L2CAP channels (signalling and ATT); one bond.
    let mut resources: HostResources<Radio, Packets, 1, 2, 1, 1> = HostResources::new();
    let stack = trouble_host::new(controller, &mut resources)
        .set_random_address(static_address(mac))
        .set_io_capabilities(IoCapabilities::NoInputNoOutput)
        .build();
    if let Some(record) = storage.borrow().settings.bond
        && stack
            .add_bond_information(bond_information(&record))
            .is_err()
    {
        warn!("the stored bond was rejected");
    }

    let server = Server::new_with_config(GapConfig::Peripheral(PeripheralConfig {
        name: name.as_str(),
        appearance: &appearance::UNKNOWN,
    }))
    .expect("the attribute table fits");

    let mut runner = stack.runner();
    let mut peripheral = stack.peripheral();
    let context = Context {
        stack: &stack,
        server: &server,
        core,
        storage,
        pairing_enabled,
    };

    let host = async {
        loop {
            if runner.run().await.is_err() {
                warn!("the BLE host stopped, restarting");
                Timer::after_millis(100).await;
            }
        }
    };
    let serve = async {
        while !SLEEPING.signaled() {
            // Dropping the advertising future stops advertising.
            match select(advertise(&mut peripheral, name.as_str()), SLEEPING.wait()).await {
                Either::First(Some(connection)) => context.session(connection).await,
                Either::First(None) => Timer::after_millis(200).await,
                Either::Second(()) => break,
            }
        }
    };
    join(host, serve).await;
}

/// Advertises the service UUID, with the name in the scan response, until a
/// central connects.
async fn advertise<'s>(
    peripheral: &mut Peripheral<'s, Radio, Packets>,
    name: &str,
) -> Option<Connection<'s, Packets>> {
    let mut data = [0; 31];
    let data_len = AdStructure::encode_slice(
        &[
            AdStructure::Flags(LE_GENERAL_DISCOVERABLE | BR_EDR_NOT_SUPPORTED),
            AdStructure::CompleteServiceUuids128(&[SERVICE_UUID.to_le_bytes()]),
        ],
        &mut data,
    )
    .ok()?;
    let mut scan = [0; 31];
    let scan_len = AdStructure::encode_slice(
        &[AdStructure::CompleteLocalName(name.as_bytes())],
        &mut scan,
    )
    .ok()?;
    let advertiser = peripheral
        .advertise(
            &Default::default(),
            Advertisement::ConnectableScannableUndirected {
                adv_data: &data[..data_len],
                scan_data: &scan[..scan_len],
            },
        )
        .await
        .ok()?;
    advertiser.accept().await.ok()
}

fn frame_of(len: usize, buf: &FrameBuf) -> Frame {
    Frame::from_slice(&buf[..len]).unwrap_or_default()
}

impl<'a> Context<'a, '_, '_> {
    fn device_info(&self) -> Frame {
        let mut buf = [0; MAX_FRAME_LEN];
        let len = self.core.borrow().device_info_frame(&mut buf);
        frame_of(len, &buf)
    }

    fn config(&self) -> Frame {
        let mut buf = [0; MAX_FRAME_LEN];
        let len = self.core.borrow().config_frame(&mut buf);
        frame_of(len, &buf)
    }

    async fn session(&self, connection: Connection<'a, Packets>) {
        let bond = self.storage.borrow().settings.bond;
        if let Some(record) = bond
            && !bond_information(&record)
                .identity
                .match_address(&connection.peer_address())
        {
            info!("refusing a central that is not the bonded phone");
            connection.disconnect();
            return;
        }
        if connection
            .set_bondable(self.pairing_enabled && bond.is_none())
            .is_err()
        {
            return;
        }
        let Ok(gatt) = connection.with_attribute_server(&self.server.server) else {
            return;
        };
        info!("central connected");
        // Set when the one-bond rule is violated: nothing more is served.
        let blocked = Cell::new(false);
        self.core.borrow_mut().connect(now_us());
        CONNECTED.lock(|cell| cell.set(true));
        SLEEP_NOTICE.reset();
        NOTICE_DONE.reset();
        BATTERY_NOW.signal(());

        // The first future to finish is always the disconnect.
        select(self.events(&gatt, &blocked), self.pump(&gatt, &blocked)).await;

        CONNECTED.lock(|cell| cell.set(false));
        self.core.borrow_mut().disconnect();
        info!("central disconnected");
    }

    async fn events(&self, gatt: &GattConnection<'_, '_, Packets>, blocked: &Cell<bool>) {
        loop {
            match gatt.next().await {
                GattConnectionEvent::Disconnected { .. } => return,
                GattConnectionEvent::RequestConnectionParams(request) => {
                    if request.accept(None, self.stack).await.is_err() {
                        warn!("connection parameter request failed");
                    }
                }
                GattConnectionEvent::Encrypted { bond, .. } => {
                    // With a bond stored, encryption without it means that a
                    // new pairing is under way.
                    if bond.is_none() && self.storage.borrow().settings.bond.is_some() {
                        self.refuse(gatt, blocked);
                    }
                }
                GattConnectionEvent::PairingComplete { bond, .. } => {
                    self.paired(gatt, blocked, bond);
                }
                GattConnectionEvent::PairingFailed(_) => warn!("pairing failed"),
                GattConnectionEvent::BondLost => warn!("the phone lost its bond"),
                GattConnectionEvent::Gatt { event } => self.gatt_event(gatt, blocked, event).await,
                _ => {}
            }
        }
    }

    fn refuse(&self, gatt: &GattConnection<'_, '_, Packets>, blocked: &Cell<bool>) {
        warn!("a second phone may not pair; hold the button 5 s at wake to reset");
        blocked.set(true);
        gatt.raw().disconnect();
    }

    fn paired(
        &self,
        gatt: &GattConnection<'_, '_, Packets>,
        blocked: &Cell<bool>,
        new: Option<BondInformation>,
    ) {
        let stored = self.storage.borrow().settings.bond;
        match (stored, new) {
            (None, Some(bond)) if bond.is_bonded => {
                let mut storage = self.storage.borrow_mut();
                storage.settings.bond = Some(bond_record(&bond));
                storage.save();
                self.core.borrow_mut().set_pairing_open(false);
                info!("bonded");
            }
            (Some(record), new) => {
                // The stack may have replaced the stored key: put it back.
                if let Some(new) = new {
                    let _ = self.stack.remove_bond_information(new.identity);
                }
                let _ = self.stack.add_bond_information(bond_information(&record));
                self.refuse(gatt, blocked);
            }
            // Access requires bonding, not just encryption.
            (None, _) => self.refuse(gatt, blocked),
        }
    }

    async fn gatt_event(
        &self,
        gatt: &GattConnection<'_, '_, Packets>,
        blocked: &Cell<bool>,
        event: GattEvent<'_, '_, Packets>,
    ) {
        let stick = &self.server.stick;
        let mut rejection = blocked
            .get()
            .then_some(AttErrorCode::INSUFFICIENT_AUTHENTICATION);
        let mut changed_config = None;
        if rejection.is_none() {
            match &event {
                // Refresh the table just before it is read.
                GattEvent::Read(read) if read.handle() == stick.device_info.handle => {
                    let _ = self.server.set(&stick.device_info, &self.device_info());
                }
                GattEvent::Read(read) if read.handle() == stick.config.handle => {
                    let _ = self.server.set(&stick.config, &self.config());
                }
                GattEvent::Write(write) if write.handle() == stick.ack.handle => {
                    write.with_data(|_, data| self.core.borrow_mut().ack_write(data, now_us()));
                }
                GattEvent::Write(write) if write.handle() == stick.command.handle => {
                    // Apply and publish the result before answering the write.
                    let reply = write
                        .with_data(|_, data| self.core.borrow_mut().command_write(data, now_us()));
                    match reply {
                        Some(reply) => {
                            if reply.persist {
                                self.persist_timeouts();
                            }
                            let config = self.config();
                            let _ = self.server.set(&stick.config, &config);
                            changed_config = Some(config);
                        }
                        None => rejection = Some(AttErrorCode::VALUE_NOT_ALLOWED),
                    }
                }
                _ => {}
            }
        }
        let reply = match rejection {
            Some(code) => event.reject(code),
            None => event.accept(),
        };
        match reply {
            Ok(reply) => reply.send().await,
            Err(_) => warn!("answering a GATT request failed"),
        }
        if let Some(config) = changed_config {
            let _ = stick.config.notify(gatt, &config, false).await;
        }
    }

    fn persist_timeouts(&self) {
        let (idle, active) = self.core.borrow().timeouts();
        let mut storage = self.storage.borrow_mut();
        storage.settings.idle_timeout_s = idle;
        storage.settings.active_timeout_s = active;
        storage.save();
    }

    /// Streams telemetry, reports `DeviceInfo` changes and sends the
    /// `PowerNotice`. Never returns.
    async fn pump(&self, gatt: &GattConnection<'_, '_, Packets>, blocked: &Cell<bool>) {
        let stick = &self.server.stick;
        // Ask for 15-30 ms, no latency, 4 s supervision and long packets once
        // the central has finished discovery.
        let mut tune_in = Some(100u32);
        let mut buf = [0; MAX_FRAME_LEN];
        loop {
            if SLEEP_NOTICE.signaled() {
                SLEEP_NOTICE.reset();
                let len = GatewayCore::<0>::power_notice_frame(&mut buf);
                if !blocked.get()
                    && stick
                        .control
                        .indicate(gatt, &frame_of(len, &buf), false)
                        .await
                        .is_err()
                {
                    warn!("PowerNotice failed");
                }
                gatt.raw().disconnect();
                NOTICE_DONE.signal(());
                core::future::pending::<()>().await;
            }
            if let Some(remaining) = tune_in {
                tune_in = remaining.checked_sub(1);
                if tune_in.is_none() {
                    self.request_link_parameters(gatt.raw()).await;
                }
            }
            if !blocked.get() {
                let info_changed = {
                    let mut core = self.core.borrow_mut();
                    core.set_mtu(gatt.raw().att_mtu());
                    core.set_subscribed(stick.telemetry.should_notify(gatt), now_us());
                    core.take_info_changed()
                };
                if info_changed {
                    let info = self.device_info();
                    let _ = stick.device_info.notify(gatt, &info, true).await;
                }
                let next = self.core.borrow_mut().next_outgoing(&mut buf);
                if let Some(len) = next {
                    if stick
                        .telemetry
                        .notify(gatt, &frame_of(len, &buf), false)
                        .await
                        .is_err()
                    {
                        // Usually no free packet buffer: back off.
                        self.core.borrow_mut().send_failed();
                        Timer::after_millis(20).await;
                    }
                    // A backlog must not starve the other tasks.
                    yield_now().await;
                    continue;
                }
            }
            Timer::after_millis(10).await;
        }
    }

    async fn request_link_parameters(&self, connection: &Connection<'_, Packets>) {
        let params = RequestedConnParams {
            min_connection_interval: Duration::from_millis(15),
            max_connection_interval: Duration::from_millis(30),
            max_latency: 0,
            min_event_length: Duration::from_millis(0),
            max_event_length: Duration::from_millis(0),
            supervision_timeout: Duration::from_secs(4),
        };
        if connection
            .update_connection_params(self.stack, &params)
            .await
            .is_err()
        {
            warn!("connection parameter update failed");
        }
        if connection
            .update_data_length(self.stack, 251, 2120)
            .await
            .is_err()
        {
            warn!("data length update failed");
        }
    }
}
