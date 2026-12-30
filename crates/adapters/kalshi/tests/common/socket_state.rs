// -------------------------------------------------------------------------------------------------
//  Copyright (C) 2015-2026 Nautech Systems Pty Ltd. All rights reserved.
//  https://nautechsystems.io
//
//  Licensed under the GNU Lesser General Public License Version 3.0 (the "License");
//  You may not use this file except in compliance with the License.
//  You may obtain a copy of the License at https://www.gnu.org/licenses/lgpl-3.0.en.html
//
//  Unless required by applicable law or agreed to in writing, software
//  distributed under the License is distributed on an "AS IS" BASIS,
//  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//  See the License for the specific language governing permissions and
//  limitations under the License.
// -------------------------------------------------------------------------------------------------

use std::time::Duration;

use nautilus_common::{
    live::runner::replace_system_event_sender,
    messages::{SystemEvent, system::SocketState},
};
use nautilus_kalshi::common::consts::{KALSHI_CLIENT_ID, KALSHI_VENUE};

/// Installs a system event sender that clients built on this thread capture.
pub(super) fn capture_system_events() -> tokio::sync::mpsc::UnboundedReceiver<SystemEvent> {
    let (sender, receiver) = tokio::sync::mpsc::unbounded_channel();
    replace_system_event_sender(sender);
    receiver
}

/// Awaits the next socket state change and checks its identity and state.
pub(super) async fn expect_socket_state(
    events: &mut tokio::sync::mpsc::UnboundedReceiver<SystemEvent>,
    endpoint: &str,
    state: SocketState,
) {
    let SystemEvent::SocketState(change) =
        tokio::time::timeout(Duration::from_secs(5), events.recv())
            .await
            .expect("Timed out waiting for a Kalshi socket state change")
            .expect("System event channel closed");

    assert_eq!(change.client_id, *KALSHI_CLIENT_ID);
    assert_eq!(change.venue, Some(*KALSHI_VENUE));
    assert_eq!(change.endpoint.as_str(), endpoint);
    assert_eq!(change.state, state);
}
