// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! The looper's events. The zones take no touch: the panel's buttons over them (open, close)
//! are the panel's, and the app subscribes to none of the zone's touches (zone_input). The
//! drawn frames reach the reducer by the looper's frame-complete listener (main.rs).

use har_platform_api::looper::{HandleEventStatus, UiEventListener};
use har_platform_api::user_input::UserInputEvent;

#[derive(Debug)]
pub struct UiListener;

impl UiEventListener for UiListener {
    fn handle_event(&mut self, _event: UserInputEvent) -> HandleEventStatus {
        HandleEventStatus::NotConsumed
    }
}
