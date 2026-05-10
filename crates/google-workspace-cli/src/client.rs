// Copyright 2026 Google LLC
//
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

//! HTTP client — wraps the library crate's client with quota-project header.

pub use google_workspace::client::{send_with_retry, shared_client};

use reqwest::header::{HeaderMap, HeaderValue};

pub fn build_client() -> Result<reqwest::Client, crate::error::GwsError> {
    let mut extra = HeaderMap::new();
    if let Some(project) = crate::auth::get_quota_project() {
        if let Ok(val) = HeaderValue::from_str(&project) {
            extra.insert("x-goog-user-project", val);
        }
    }
    google_workspace::client::build_client_with_headers(extra)
}
