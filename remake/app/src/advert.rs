use crate::bankruptcy::Ports;
use crate::ports::{wait_for_key, View};

pub fn show_toolkit_advert(p: &mut Ports) {
    p.presenter.show(View::ToolkitAdvert);
    wait_for_key(p.input);
    p.presenter.show(View::ToolkitAdvertMore);
    wait_for_key(p.input);
}
