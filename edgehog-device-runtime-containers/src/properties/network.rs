// This file is part of Edgehog.
//
// Copyright 2024, 2026 SECO Mind Srl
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
//
// SPDX-License-Identifier: Apache-2.0

//! Available [`Image`](crate::docker::image::Image) property.

use astarte_device_sdk::AstarteData;
pub use astarte_device_sdk::Client;
use bollard::plugin::IpamConfig;
use bollard::plugin::NetworkInspect;
use bollard::plugin::SubnetStatus;
use std::collections::HashMap;
use std::fmt::Display;
use std::num::TryFromIntError;
use tracing_subscriber::fmt::format;
use uuid::Uuid;

use super::{AvailableProp, PropertyError};

const INTERFACE: &str = "io.edgehog.devicemanager.apps.AvailableNetworks";

/// Available network property.
#[derive(Debug, Clone)]
pub(crate) struct AvailableNetwork<'a> {
    id: &'a Uuid,
    network_status: AvailableNetworkStatus,
}

impl<'a> AvailableNetwork<'a> {
    pub(crate) fn new(id: &'a Uuid) -> Self {
        Self {
            id,
            network_status: AvailableNetworkStatus::default(),
        }
    }

    pub(crate) fn with_inspect(id: &'a Uuid, net_inspect: NetworkInspect) -> Self {
        Self {
            id,
            network_status: AvailableNetworkStatus::from(net_inspect),
        }
    }

    async fn send_status<D>(&self, device: &mut D) -> Result<(), PropertyError>
    where
        D: Client + Send + Sync + 'static,
    {
        Self::send_opt_field(
            self.id(),
            device,
            "status/ipam/subnets/subnets", //remove one subnets
            self.network_status.subnets.clone(),
        )
        .await?;

        Self::send_opt_field(
            self.id(),
            device,
            "status/ipam/subnets/ipsInUse",
            dbg!(self.network_status.ips_in_use.clone()),
        )
        .await?;
        Self::send_opt_field(
            self.id(),
            device,
            "status/ipam/subnets/dynamicIpsAvailable",
            self.network_status.dynamic_ips_available.clone(),
        )
        .await?;

        Self::send_opt_field(
            self.id(),
            device,
            "ipam/config/subnets",
            self.network_status.ipam_config_subnet.clone(),
        )
        .await?;
        Self::send_opt_field(
            self.id(),
            device,
            "ipam/config/ipRanges",
            self.network_status.ipam_config_ip_range.clone(),
        )
        .await?;
        Self::send_opt_field(
            self.id(),
            device,
            "ipam/config/gateways",
            self.network_status.ipam_config_gateway.clone(),
        )
        .await?;

        Ok(())
    }
}

impl<'a> AvailableProp for AvailableNetwork<'a> {
    type Data = bool;

    fn interface() -> &'static str {
        INTERFACE
    }

    fn id(&self) -> &Uuid {
        self.id
    }

    fn field() -> &'static str {
        "created"
    }

    async fn send<D>(&self, device: &mut D, data: Self::Data) -> Result<(), PropertyError>
    where
        D: Client + Send + Sync + 'static,
    {
        Self::send_field(self.id(), device, "created", data).await?;
        Self::send_status(&self, device).await?;

        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct AvailableNetworkStatus {
    subnets: Option<Vec<String>>,
    ips_in_use: Option<Vec<i64>>,
    dynamic_ips_available: Option<Vec<i64>>,
    ipam_config_subnet: Option<Vec<String>>,
    ipam_config_ip_range: Option<Vec<String>>,
    ipam_config_gateway: Option<Vec<String>>,
}

impl AvailableNetworkStatus {
    pub(crate) fn new(
        subnets: Option<Vec<String>>,
        ips_in_use: Option<Vec<i64>>,
        dynamic_ips_available: Option<Vec<i64>>,
        ipam_config_subnet: Option<Vec<String>>,
        ipam_config_ip_range: Option<Vec<String>>,
        ipam_config_gateway: Option<Vec<String>>,
    ) -> Self {
        Self {
            subnets,
            ips_in_use,
            dynamic_ips_available,
            ipam_config_subnet,
            ipam_config_ip_range,
            ipam_config_gateway,
        }
    }
}

impl From<NetworkInspect> for AvailableNetworkStatus {
    fn from(net_inspect: NetworkInspect) -> Self {
        let mut subnets = Some(Vec::new());
        let mut ips_in_use = Some(Vec::new());
        let mut dynamic_ips_available = Some(Vec::new());
        let mut ipam_config_subnet = Some(Vec::new());
        let mut ipam_config_ip_range = Some(Vec::new());
        let mut ipam_config_gateway = Some(Vec::new());

        let status = net_inspect.status.and_then(|status| status.ipam?.subnets);

        if let Some(status) = status {
            let mut subnet_vec = Vec::new();
            let mut ips_in_use_vec = Vec::new();
            let mut dynamic_ips_available_vec = Vec::new();

            for (subnet, subnet_status) in status.into_iter() {
                subnet_vec.push(subnet);
                let ip_in_use = subnet_status
                    .ips_in_use
                    .and_then(|value| {
                        i64::try_from(value)
                            .inspect_err(
                                |error| tracing::error!(%error, "couldn't convert ips in use"),
                            )
                            .ok()
                    })
                    .unwrap_or(-1);
                ips_in_use_vec.push(ip_in_use);

                let dynamic_ip_available = subnet_status
                    .dynamic_ips_available
                    .and_then(|value| {
                        i64::try_from(value)
                            .inspect_err(
                                |error| tracing::error!(%error, "couldn't convert dynamic ips available"),
                            )
                            .ok()
                    })
                    .unwrap_or(-1);
                dynamic_ips_available_vec.push(dynamic_ip_available);
            }

            subnets = Some(subnet_vec);
            ips_in_use = Some(ips_in_use_vec);
            dynamic_ips_available = Some(dynamic_ips_available_vec);
        }

        let ipam_configs = net_inspect.ipam.and_then(|ipam| ipam.config);

        if let Some(ipam_configs) = ipam_configs {
            let mut ipam_config_subnet_vec = Vec::new();
            let mut ipam_config_ip_range_vec = Vec::new();
            let mut ipam_config_gateway_vec = Vec::new();

            for ipam_config in ipam_configs {
                ipam_config_subnet_vec.push(ipam_config.subnet.unwrap_or("".to_string()));
                ipam_config_ip_range_vec.push(ipam_config.ip_range.unwrap_or("".to_string()));
                ipam_config_gateway_vec.push(ipam_config.gateway.unwrap_or("".to_string()));
            }
            ipam_config_subnet = Some(ipam_config_subnet_vec);
            ipam_config_ip_range = Some(ipam_config_ip_range_vec);
            ipam_config_gateway = Some(ipam_config_gateway_vec);
        }
        Self {
            subnets,
            ips_in_use,
            dynamic_ips_available,
            ipam_config_subnet,
            ipam_config_ip_range,
            ipam_config_gateway,
        }
    }
}

#[cfg(test)]
mod tests {
    use astarte_device_sdk::AstarteData;
    use astarte_device_sdk::pairing::api::PairingApi;
    use astarte_device_sdk::store::SqliteStore;
    use astarte_device_sdk::transport::mqtt::Mqtt;
    use astarte_device_sdk_mock::{MockDeviceClient, mockall::Sequence};
    use mockall::predicate;
    use uuid::Uuid;

    use super::*;

    #[tokio::test]
    async fn should_store_network() {
        let id = Uuid::new_v4();

        let network = AvailableNetwork::new(&id);

        let mut client = MockDeviceClient::<Mqtt<SqliteStore, PairingApi>>::new();
        let mut seq = Sequence::new();

        client
            .expect_set_property()
            .once()
            .in_sequence(&mut seq)
            .with(
                predicate::eq("io.edgehog.devicemanager.apps.AvailableNetworks"),
                predicate::eq(format!("/{id}/created")),
                predicate::eq(AstarteData::Boolean(true)),
            )
            .returning(|_, _, _| Ok(()));

        network.send(&mut client, true).await.unwrap();
    }

    #[tokio::test]
    async fn should_unset_network() {
        let id = Uuid::new_v4();

        let network = AvailableNetwork::new(&id);

        let mut client = MockDeviceClient::<Mqtt<SqliteStore, PairingApi>>::new();
        let mut seq = Sequence::new();

        client
            .expect_unset_property()
            .once()
            .in_sequence(&mut seq)
            .with(
                predicate::eq("io.edgehog.devicemanager.apps.AvailableNetworks"),
                predicate::eq(format!("/{id}/created")),
            )
            .returning(|_, _| Ok(()));

        network.unset(&mut client).await.unwrap();
    }
}
