use std::collections::HashMap;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::EventLoop;
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::{Window, WindowId};

pub enum AxisInput {
    ThumbLeftX,
    ThumbLeftY,
    ThumbRightX,
    ThumbRightY,
    LeftTrigger,
    RightTrigger,
}

struct App {
    window: Option<Window>,
    gamepad: vigem_client::XGamepad,
    target: vigem_client::Xbox360Wired<vigem_client::Client>,
    buttons_map: HashMap<winit::keyboard::KeyCode, u16>,
    axis_map: HashMap<winit::keyboard::KeyCode, (AxisInput, i32)>,
}
impl App {
    fn new() -> Self {
        // Connect to the ViGEmBus driver
        let client = vigem_client::Client::connect().unwrap();

        // Create the virtual controller target
        let id = vigem_client::TargetId::XBOX360_WIRED;
        let mut target = vigem_client::Xbox360Wired::new(client, id);

        // Plugin the virtual controller
        target.plugin().unwrap();

        // Wait for the virtual controller to be ready to accept updates
        target.wait_ready().unwrap();

        let buttons_map = HashMap::from([
            // ABXY
            (winit::keyboard::KeyCode::KeyI, vigem_client::XButtons::X),
            (winit::keyboard::KeyCode::KeyO, vigem_client::XButtons::Y),
            (winit::keyboard::KeyCode::KeyK, vigem_client::XButtons::A),
            (winit::keyboard::KeyCode::KeyL, vigem_client::XButtons::B),
            // LR BUTTON
            (winit::keyboard::KeyCode::KeyJ, vigem_client::XButtons::LB),
            (
                winit::keyboard::KeyCode::Semicolon,
                vigem_client::XButtons::RB,
            ),
            // LR BUTTON
            (winit::keyboard::KeyCode::KeyF, vigem_client::XButtons::LB),
            (winit::keyboard::KeyCode::KeyH, vigem_client::XButtons::RB),
            // THUMB BUTTON
            (
                winit::keyboard::KeyCode::KeyY,
                vigem_client::XButtons::LTHUMB,
            ),
            (
                winit::keyboard::KeyCode::BracketLeft,
                vigem_client::XButtons::RTHUMB,
            ),
            // THUMB BUTTON
            // (
            //     winit::keyboard::KeyCode::KeyZ,
            //     vigem_client::XButtons::LTHUMB,
            // ),
            // (
            //     winit::keyboard::KeyCode::KeyX,
            //     vigem_client::XButtons::RTHUMB,
            // ),
            // ABXY 2
            // (winit::keyboard::KeyCode::KeyM, vigem_client::XButtons::X),
            // (winit::keyboard::KeyCode::KeyO, vigem_client::XButtons::Y),
            // (winit::keyboard::KeyCode::KeyZ, vigem_client::XButtons::A),
            // (winit::keyboard::KeyCode::KeyX, vigem_client::XButtons::B),
            // Dpad
            (
                winit::keyboard::KeyCode::ArrowUp,
                vigem_client::XButtons::UP,
            ),
            (
                winit::keyboard::KeyCode::ArrowLeft,
                vigem_client::XButtons::LEFT,
            ),
            (
                winit::keyboard::KeyCode::ArrowDown,
                vigem_client::XButtons::DOWN,
            ),
            (
                winit::keyboard::KeyCode::ArrowRight,
                vigem_client::XButtons::RIGHT,
            ),
            // START / BACK
            (
                winit::keyboard::KeyCode::Enter,
                vigem_client::XButtons::START,
            ),
            (
                winit::keyboard::KeyCode::Backslash,
                vigem_client::XButtons::BACK,
            ),
        ]);
        let axis_map = HashMap::from([
            // Left Thumb
            (winit::keyboard::KeyCode::KeyA, (AxisInput::ThumbLeftX, -1)),
            (winit::keyboard::KeyCode::KeyD, (AxisInput::ThumbLeftX, 1)),
            (winit::keyboard::KeyCode::KeyW, (AxisInput::ThumbLeftY, 1)),
            (winit::keyboard::KeyCode::KeyS, (AxisInput::ThumbLeftY, -1)),
            // Right Thumb
            (winit::keyboard::KeyCode::KeyV, (AxisInput::ThumbRightX, -1)),
            (winit::keyboard::KeyCode::KeyN, (AxisInput::ThumbRightX, 1)),
            (winit::keyboard::KeyCode::KeyG, (AxisInput::ThumbRightY, 1)),
            (winit::keyboard::KeyCode::KeyB, (AxisInput::ThumbRightY, -1)),
            // Trigger
            (winit::keyboard::KeyCode::KeyU, (AxisInput::LeftTrigger, -1)),
            (
                winit::keyboard::KeyCode::KeyP,
                (AxisInput::RightTrigger, -1),
            ),
            // Trigger
            (winit::keyboard::KeyCode::KeyQ, (AxisInput::LeftTrigger, -1)),
            (
                winit::keyboard::KeyCode::KeyE,
                (AxisInput::RightTrigger, -1),
            ),
        ]);

        // The input state of the virtual controller
        let gamepad = vigem_client::XGamepad::default();

        Self {
            window: Default::default(),
            gamepad,
            target,
            buttons_map,
            axis_map,
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.window = Some(
            event_loop
                .create_window(
                    winit::window::WindowAttributes::default()
                        // .with_transparent(true)
                        .with_title("Win Controller")
                        // .with_enabled_buttons(WindowButtons::CLOSE | WindowButtons::MINIMIZE)
                        .with_inner_size(winit::dpi::LogicalSize::new(256.0, 64.0)),
                )
                .unwrap(),
        );
    }

    fn device_event(
        &mut self,
        _event_loop: &ActiveEventLoop,
        _device_id: winit::event::DeviceId,
        event: winit::event::DeviceEvent,
    ) {
        if let winit::event::DeviceEvent::Key(raw_key_event) = event
            && let winit::keyboard::PhysicalKey::Code(key_code) = raw_key_event.physical_key
        {
            if let Some(mapping) = self.buttons_map.get(&key_code) {
                match raw_key_event.state {
                    winit::event::ElementState::Pressed => {
                        self.gamepad.buttons.raw |= *mapping;
                    }
                    winit::event::ElementState::Released => {
                        self.gamepad.buttons.raw &= !*mapping;
                    }
                }
            }

            if let Some(mapping) = self.axis_map.get(&key_code) {
                match mapping.0 {
                    AxisInput::ThumbLeftX => match raw_key_event.state {
                        winit::event::ElementState::Pressed => {
                            self.gamepad.thumb_lx = if mapping.1 > 0 { i16::MAX } else { i16::MIN };
                        }
                        winit::event::ElementState::Released => {
                            self.gamepad.thumb_lx = 0;
                        }
                    },
                    AxisInput::ThumbLeftY => match raw_key_event.state {
                        winit::event::ElementState::Pressed => {
                            self.gamepad.thumb_ly = if mapping.1 > 0 { i16::MAX } else { i16::MIN };
                        }
                        winit::event::ElementState::Released => {
                            self.gamepad.thumb_ly = 0;
                        }
                    },
                    AxisInput::ThumbRightX => match raw_key_event.state {
                        winit::event::ElementState::Pressed => {
                            self.gamepad.thumb_rx = if mapping.1 > 0 { i16::MAX } else { i16::MIN };
                        }
                        winit::event::ElementState::Released => {
                            self.gamepad.thumb_rx = 0;
                        }
                    },
                    AxisInput::ThumbRightY => match raw_key_event.state {
                        winit::event::ElementState::Pressed => {
                            self.gamepad.thumb_ry = if mapping.1 > 0 { i16::MAX } else { i16::MIN };
                        }
                        winit::event::ElementState::Released => {
                            self.gamepad.thumb_ry = 0;
                        }
                    },
                    AxisInput::LeftTrigger => match raw_key_event.state {
                        winit::event::ElementState::Pressed => {
                            self.gamepad.left_trigger = u8::MAX;
                        }
                        winit::event::ElementState::Released => {
                            self.gamepad.left_trigger = 0;
                        }
                    },
                    AxisInput::RightTrigger => match raw_key_event.state {
                        winit::event::ElementState::Pressed => {
                            self.gamepad.right_trigger = u8::MAX;
                        }
                        winit::event::ElementState::Released => {
                            self.gamepad.right_trigger = 0;
                        }
                    },
                }
            }
        }

        let result = self.target.update(&self.gamepad);
        match result {
            Ok(_) => {}
            Err(error) => {
                println!("error: {:?}", error);
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                println!("The close button was pressed; stopping");
                event_loop.exit();
            }
            WindowEvent::RedrawRequested => {
                // Redraw the application.
                //
                // It's preferable for applications that do not render continuously to render in
                // this event rather than in AboutToWait, since rendering in here allows
                // the program to gracefully handle redraws requested by the OS.

                // Draw.

                // Queue a RedrawRequested event.
                //
                // You only need to call this if you've determined that you need to redraw in
                // applications which do not always need to. Applications that redraw continuously
                // can render here instead.
                self.window.as_ref().unwrap().request_redraw();
            }
            _ => (),
        }
    }
}

fn main() {
    let event_loop = EventLoop::new().unwrap();

    event_loop.set_control_flow(ControlFlow::Wait);

    event_loop.listen_device_events(winit::event_loop::DeviceEvents::Always);

    let mut app = App::new();
    let _ = event_loop.run_app(&mut app);
}
