use std::{
    env,
    error::Error,
    fs::{File, OpenOptions},
    io,
    os::{
        fd::{AsFd, AsRawFd},
        unix::net::UnixStream,
    },
};

use gbm::{BufferObject, BufferObjectFlags, Device, Format, Modifier};
use wayland_client::{
    Connection, Dispatch, QueueHandle, delegate_noop,
    globals::{GlobalListContents, registry_queue_init},
    protocol::{
        wl_buffer::WlBuffer,
        wl_compositor::WlCompositor,
        wl_output::{Transform, WlOutput},
        wl_registry,
        wl_surface::WlSurface,
    },
};
use wayland_protocols::{
    wp::{
        linux_dmabuf::zv1::client::{
            zwp_linux_buffer_params_v1::{Flags as DmabufFlags, ZwpLinuxBufferParamsV1},
            zwp_linux_dmabuf_v1::ZwpLinuxDmabufV1,
        },
        viewporter::client::{wp_viewport::WpViewport, wp_viewporter::WpViewporter},
    },
    xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base},
};
use wayland_protocols_wlr::screencopy::v1::client::{
    zwlr_screencopy_frame_v1 as screencopy, zwlr_screencopy_manager_v1::ZwlrScreencopyManagerV1,
};

type AppResult<T> = Result<T, Box<dyn Error>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Layout {
    width: u32,
    height: u32,
    fourcc: u32,
}

struct Damage {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

#[derive(Default)]
struct Capture {
    layout: Option<Layout>,
    offers_done: bool,
    ready: bool,
    failed: bool,
    damage: Vec<Damage>,
}

#[derive(Default)]
struct Display {
    configured: bool,
    resize_pending: bool,
    size: (i32, i32),
    closed: bool,
    busy: [bool; 2],
}

struct Buffer {
    _allocation: BufferObject<()>,
    capture: WlBuffer,
    display: WlBuffer,
}

fn import<
    U: Send + Sync + 'static,
    S: Dispatch<WlBuffer, U> + Dispatch<ZwpLinuxBufferParamsV1, ()> + 'static,
>(
    dmabuf: &ZwpLinuxDmabufV1,
    queue: &QueueHandle<S>,
    allocation: &BufferObject<()>,
    layout: Layout,
    data: U,
) -> AppResult<WlBuffer> {
    let params = dmabuf.create_params(queue, ());
    let modifier = u64::from(allocation.modifier());
    for plane in 0..allocation.plane_count() {
        let idx = plane as i32;
        let fd = allocation.fd_for_plane(idx)?;
        params.add(
            fd.as_fd(),
            plane,
            allocation.offset(idx),
            allocation.stride_for_plane(idx),
            (modifier >> 32) as u32,
            modifier as u32,
        );
    }
    let buffer = params.create_immed(
        layout.width as i32,
        layout.height as i32,
        layout.fourcc,
        DmabufFlags::empty(),
        queue,
        data,
    );
    params.destroy();
    Ok(buffer)
}

impl Dispatch<screencopy::ZwlrScreencopyFrameV1, ()> for Capture {
    fn event(
        state: &mut Self,
        _: &screencopy::ZwlrScreencopyFrameV1,
        event: screencopy::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            screencopy::Event::LinuxDmabuf {
                format,
                width,
                height,
            } => {
                state.layout = Some(Layout {
                    width,
                    height,
                    fourcc: format,
                });
            }
            screencopy::Event::BufferDone => state.offers_done = true,
            screencopy::Event::Ready { .. } => state.ready = true,
            screencopy::Event::Failed => state.failed = true,
            screencopy::Event::Damage {
                x,
                y,
                width,
                height,
            } => {
                state.damage.push(Damage {
                    x,
                    y,
                    width,
                    height,
                });
            }
            _ => {}
        }
    }
}

impl Dispatch<xdg_wm_base::XdgWmBase, ()> for Display {
    fn event(
        _: &mut Self,
        shell: &xdg_wm_base::XdgWmBase,
        event: xdg_wm_base::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_wm_base::Event::Ping { serial } = event {
            shell.pong(serial);
        }
    }
}

impl Dispatch<xdg_surface::XdgSurface, ()> for Display {
    fn event(
        state: &mut Self,
        surface: &xdg_surface::XdgSurface,
        event: xdg_surface::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let xdg_surface::Event::Configure { serial } = event {
            surface.ack_configure(serial);
            state.configured = true;
            state.resize_pending = true;
        }
    }
}

impl Dispatch<xdg_toplevel::XdgToplevel, ()> for Display {
    fn event(
        state: &mut Self,
        _: &xdg_toplevel::XdgToplevel,
        event: xdg_toplevel::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            xdg_toplevel::Event::Configure { width, height, .. } => state.size = (width, height),
            xdg_toplevel::Event::Close => state.closed = true,
            _ => {}
        }
    }
}

impl Dispatch<WlBuffer, usize> for Display {
    fn event(
        state: &mut Self,
        _: &WlBuffer,
        event: wayland_client::protocol::wl_buffer::Event,
        slot: &usize,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wayland_client::protocol::wl_buffer::Event::Release = event {
            state.busy[*slot] = false;
        }
    }
}

macro_rules! ignore_registry {
    ($state:ty) => {
        impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for $state {
            fn event(
                _: &mut Self,
                _: &wl_registry::WlRegistry,
                _: wl_registry::Event,
                _: &GlobalListContents,
                _: &Connection,
                _: &QueueHandle<Self>,
            ) {
            }
        }
    };
}
ignore_registry!(Capture);
ignore_registry!(Display);
delegate_noop!(Capture: ignore WlOutput);
delegate_noop!(Capture: ignore ZwlrScreencopyManagerV1);
delegate_noop!(Capture: ignore ZwpLinuxDmabufV1);
delegate_noop!(Capture: ignore ZwpLinuxBufferParamsV1);
delegate_noop!(Capture: ignore WlBuffer);
delegate_noop!(Display: ignore WlCompositor);
delegate_noop!(Display: ignore WlSurface);
delegate_noop!(Display: ignore ZwpLinuxDmabufV1);
delegate_noop!(Display: ignore ZwpLinuxBufferParamsV1);
delegate_noop!(Display: ignore WpViewporter);
delegate_noop!(Display: ignore WpViewport);

fn scale_to_window(layout: Layout, (width, height): (i32, i32)) -> (i32, i32) {
    if width <= 0 || height <= 0 {
        return (layout.width as i32, layout.height as i32);
    }
    let scale = (f64::from(width) / f64::from(layout.width))
        .min(f64::from(height) / f64::from(layout.height));
    (
        (f64::from(layout.width) * scale) as i32,
        (f64::from(layout.height) * scale) as i32,
    )
}

fn allocate(
    device: &Device<File>,
    layout: Layout,
    capture_dmabuf: &ZwpLinuxDmabufV1,
    display_dmabuf: &ZwpLinuxDmabufV1,
    capture_queue: &QueueHandle<Capture>,
    display_queue: &QueueHandle<Display>,
    slot: usize,
) -> AppResult<Buffer> {
    let format = Format::try_from(layout.fourcc)?;
    let allocation = device.create_buffer_object_with_modifiers2::<()>(
        layout.width,
        layout.height,
        format,
        [Modifier::Linear].into_iter(),
        BufferObjectFlags::RENDERING,
    )?;
    eprintln!(
        "GPU buffer {slot}: {format:?}, modifier {:?}",
        allocation.modifier()
    );
    let capture = import(capture_dmabuf, capture_queue, &allocation, layout, ())?;
    let display = import(display_dmabuf, display_queue, &allocation, layout, slot)?;
    Ok(Buffer {
        _allocation: allocation,
        capture,
        display,
    })
}

fn main() -> AppResult<()> {
    let mut args = env::args_os().skip(1);
    let socket = args
        .next()
        .ok_or("usage: niri-desk-preview CAPTURE_SOCKET DRM_RENDER_NODE DESK_NAME")?;
    let node = args.next().ok_or("missing DRM render node")?;
    let name = args.next().ok_or("missing desk name")?;
    let name = name.to_str().ok_or("invalid desk name")?;
    let device = Device::new(OpenOptions::new().read(true).write(true).open(&node)?)?;
    let source = Connection::from_socket(UnixStream::connect(socket)?)?;
    let host = Connection::connect_to_env()?;
    let (source_globals, mut source_events) = registry_queue_init::<Capture>(&source)?;
    let (host_globals, mut host_events) = registry_queue_init::<Display>(&host)?;
    let source_queue = source_events.handle();
    let host_queue = host_events.handle();
    let manager: ZwlrScreencopyManagerV1 = source_globals.bind(&source_queue, 3..=3, ())?;
    let output: WlOutput = source_globals.bind(&source_queue, 1..=4, ())?;
    let source_dmabuf: ZwpLinuxDmabufV1 = source_globals.bind(&source_queue, 3..=3, ())?;
    let host_dmabuf: ZwpLinuxDmabufV1 = host_globals.bind(&host_queue, 3..=3, ())?;
    let compositor: WlCompositor = host_globals.bind(&host_queue, 4..=6, ())?;
    let shell: xdg_wm_base::XdgWmBase = host_globals.bind(&host_queue, 1..=6, ())?;
    let viewporter: WpViewporter = host_globals.bind(&host_queue, 1..=1, ())?;
    let surface = compositor.create_surface(&host_queue, ());
    // This desk's nested niri winit backend returns bottom-up DMA-BUF frames.
    // Apply the vertical flip in the host compositor without reading pixels back.
    surface.set_buffer_transform(Transform::Flipped180);
    let viewport = viewporter.get_viewport(&surface, &host_queue, ());
    let shell_surface = shell.get_xdg_surface(&surface, &host_queue, ());
    let toplevel = shell_surface.get_toplevel(&host_queue, ());
    toplevel.set_app_id("niri-desk-preview".into());
    toplevel.set_title(format!("{name} · GPU 实时预览"));
    surface.commit();
    let mut capture = Capture::default();
    let mut display = Display::default();
    let mut buffers = None;
    let mut layout = None;
    let mut pending_frame = None;
    let mut slot = None;
    let mut shown = 0u64;

    while !display.closed {
        source_events.dispatch_pending(&mut capture)?;
        host_events.dispatch_pending(&mut display)?;
        if display.closed {
            break;
        }
        if capture.failed {
            return Err("the background compositor rejected DMA-BUF capture".into());
        }
        if display.resize_pending {
            if let Some(current_layout) = layout.filter(|_| shown > 0) {
                let (width, height) = scale_to_window(current_layout, display.size);
                viewport.set_destination(width, height);
                surface.commit();
            }
            display.resize_pending = false;
        }
        if display.configured {
            if pending_frame.is_none() {
                capture = Capture::default();
                pending_frame = Some(manager.capture_output(1, &output, &source_queue, ()));
            }
            let frame = pending_frame.as_ref().unwrap();
            if capture.offers_done && !capture.ready && slot.is_none() {
                let offered = capture
                    .layout
                    .ok_or("the background output did not offer DMA-BUF capture")?;
                if layout.is_none() {
                    layout = Some(offered);
                    buffers = Some([
                        allocate(
                            &device,
                            offered,
                            &source_dmabuf,
                            &host_dmabuf,
                            &source_queue,
                            &host_queue,
                            0,
                        )?,
                        allocate(
                            &device,
                            offered,
                            &source_dmabuf,
                            &host_dmabuf,
                            &source_queue,
                            &host_queue,
                            1,
                        )?,
                    ]);
                }
                if layout != Some(offered) {
                    return Err("the background output geometry changed".into());
                }
                if let Some(index) = display.busy.iter().position(|busy| !busy) {
                    let buffer = &buffers.as_ref().unwrap()[index].capture;
                    if shown == 0 {
                        frame.copy(buffer);
                    } else {
                        frame.copy_with_damage(buffer);
                    }
                    slot = Some(index);
                }
            }
            if capture.ready {
                let index = slot.take().ok_or("capture completed without a buffer")?;
                let layout = layout.unwrap();
                let (width, height) = scale_to_window(layout, display.size);
                viewport.set_destination(width, height);
                surface.attach(Some(&buffers.as_ref().unwrap()[index].display), 0, 0);
                if shown == 0 {
                    surface.damage_buffer(0, 0, layout.width as i32, layout.height as i32);
                } else {
                    for rect in &capture.damage {
                        // Capture damage is top-down, while wl_surface.damage_buffer
                        // uses the untransformed coordinates of the bottom-up buffer.
                        let y = layout.height as i32 - rect.y as i32 - rect.height as i32;
                        surface.damage_buffer(
                            rect.x as i32,
                            y,
                            rect.width as i32,
                            rect.height as i32,
                        );
                    }
                }
                surface.commit();
                display.busy[index] = true;
                pending_frame.take().unwrap().destroy();
                capture.ready = false;
                shown += 1;
                if shown == 1 || shown.is_multiple_of(120) {
                    eprintln!("Presented {shown} DMA-BUF frames on {:?}", node);
                }
                // Request the next frame before going back to polling.
                continue;
            }
        }
        source.flush()?;
        host.flush()?;
        let (Some(source_read), Some(host_read)) = (source.prepare_read(), host.prepare_read())
        else {
            continue;
        };
        let mut fds = [
            libc::pollfd {
                fd: source_read.connection_fd().as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
            libc::pollfd {
                fd: host_read.connection_fd().as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            },
        ];
        // SAFETY: fds is a live array of two pollfd entries, and poll never keeps the pointer.
        if unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, -1) } < 0 {
            let error = io::Error::last_os_error();
            if error.kind() == io::ErrorKind::Interrupted {
                continue;
            }
            return Err(error.into());
        }
        if fds[0].revents != 0 {
            source_read.read()?;
        }
        if fds[1].revents != 0 {
            host_read.read()?;
        }
    }
    Ok(())
}
