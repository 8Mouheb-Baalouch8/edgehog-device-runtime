use astarte_device_sdk::AstarteData;
use diesel::query_dsl::methods::{FilterDsl, SelectDsl};
use diesel::{ExpressionMethods, RunQueryDsl, delete, insert_or_ignore_into, update};
use edgehog_store::conversions::SqlUuid;
use edgehog_store::db::HandleError;
use edgehog_store::models::QueryModel;
use edgehog_store::models::containers::network_options::NetworkOptions;
use edgehog_store::models::containers::network_options::NetworkOptionsStatus;
use edgehog_store::schema::containers::network_options;
use tracing::instrument;
use uuid::Uuid;

use crate::requests::container::CreateContainer;
use crate::requests::network::CreateNetwork;
use crate::requests::network_options::CreateNetworkOptions;

use std::fmt::Display;

use super::{Result, StateStore, StoreError};
use serde::{Deserialize, Serialize};

fn serialize_string_vec(
    value: &Option<Vec<String>>,
) -> std::result::Result<Option<String>, StoreError> {
    value
        .as_ref()
        .map(serde_json::to_string)
        .transpose()
        .map_err(|_err| StoreError::Conversion {
            ctx: "couldn't convert to json".to_string(),
        })
}

impl StateStore {
    /// Stores the network options received from the CreateRequest
    #[instrument(skip_all, fields(%create_network_options.id))]
    pub(crate) async fn create_network_options(
        &self,
        create_network_options: CreateNetworkOptions,
    ) -> Result<()> {
        let dm_value: NetworkOptions = NetworkOptions::from(create_network_options);

        self.handle
            .for_write(move |writer| {
                insert_or_ignore_into(network_options::table)
                    .values(&dm_value)
                    .execute(writer)?;

                // insert_or_ignore_into(container_network_options::table)
                //     .values(ContainerMissingNetworkOptions::find_by_network_options(
                //         &dm_value.id,
                //     ))
                //     .execute(writer)?;

                // delete(ContainerMissingNetworkOptions::find_by_network_options(
                //     &dm_value.id,
                // ))
                // .execute(writer)?;

                Ok(())
            })
            .await?;

        Ok(())
    }

    /// Updates the state of a network_options
    #[instrument(skip(self))]
    pub(crate) async fn update_network_options_status(
        &self,
        network_options_id: Uuid,
        status: NetworkOptionsStatus,
    ) -> Result<()> {
        self.handle
            .for_write(move |writer| {
                let updated = update(NetworkOptions::find_id(&SqlUuid::new(network_options_id)))
                    .set(network_options::status.eq(status))
                    .execute(writer)?;

                HandleError::check_modified(updated, 1)?;

                Ok(())
            })
            .await?;

        Ok(())
    }

    /// Deletes a [`NetworkOptions`]
    #[instrument(skip(self))]
    pub(crate) async fn delete_network_options(&self, network_options_id: Uuid) -> Result<()> {
        self.handle
            .for_write(move |writer| {
                let updated = delete(NetworkOptions::find_id(&SqlUuid::new(network_options_id)))
                    .execute(writer)?;

                HandleError::check_modified(updated, 1)?;

                Ok(())
            })
            .await?;

        Ok(())
    }

    #[instrument(skip(self))]
    pub(crate) async fn load_network_options_to_publish(&self) -> Result<Vec<SqlUuid>> {
        let network_options = self
            .handle
            .for_read(move |reader| {
                let network_options = network_options::table
                    .select(network_options::id)
                    .load::<SqlUuid>(reader)?;

                Ok(network_options)
            })
            .await?;

        Ok(network_options)
    }
}

impl From<CreateNetworkOptions> for NetworkOptions {
    fn from(
        CreateNetworkOptions {
            id,
            deployment_id,
            container_id,
            network_id,
            ipv4_address,
            ipv6_address,
            link_local_ips,
            links,
            mac_address,
            aliases,
            driver_opt_keys,
            driver_opt_values,
            gw_priority,
            gateway,
            ip_address,
            ip_prefix_len,
            ipv6_gateway,
            global_ipv6_address,
            global_ipv6_prefix_len,
            dns_names,
        }: CreateNetworkOptions,
    ) -> Self {
        Self {
            id: SqlUuid::new(id),
            container_id: SqlUuid::new(container_id),
            network_id: SqlUuid::new(network_id),
            status: NetworkOptionsStatus::default(),
            ipv4_address,
            ipv6_address,
            link_local_ips: match serialize_string_vec(&link_local_ips) {
                Ok(value) => value,
                Err(_) => None,
            },
            links: match serialize_string_vec(&links) {
                Ok(value) => value,
                Err(_) => None,
            },
            mac_address,
            aliases: match serialize_string_vec(&aliases) {
                Ok(value) => value,
                Err(_) => None,
            },
            driver_opt_keys: match serialize_string_vec(&driver_opt_keys) {
                Ok(value) => value,
                Err(_) => None,
            },
            driver_opt_values: match serialize_string_vec(&driver_opt_values) {
                Ok(value) => value,
                Err(_) => None,
            },
            gw_priority,
            gateway,
            ip_address,
            ip_prefix_len,
            ipv6_gateway,
            global_ipv6_address,
            global_ipv6_prefix_len,
            dns_names: match serialize_string_vec(&dns_names) {
                Ok(value) => value,
                Err(_) => None,
            },
        }
    }
}
#[derive(Debug, thiserror::Error)]
pub(crate) enum NetworkOptionsError {
    Error,
}

impl Display for NetworkOptionsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NetworkOptionsError::Error => write!(f, "Error"),
        }
    }
}

impl From<NetworkOptionsError> for AstarteData {
    fn from(value: NetworkOptionsError) -> Self {
        AstarteData::String(value.to_string())
    }
}

#[cfg(test)]
pub(crate) mod tests {

    use crate::requests::container::tests::create_container_req;
    use crate::requests::deployment::CreateDeployment;
    use crate::requests::{ReqUuid, VecReqUuid};

    use super::*;

    use diesel::OptionalExtension;
    use edgehog_store::db;
    use pretty_assertions::assert_eq;
    use tempfile::TempDir;

    use crate::requests::device_mapping::tests::create_device_mapping_req;
    use crate::requests::device_request::tests::create_device_request;
    use crate::requests::env_file::tests::create_env_file_req;
    use crate::requests::file_bind::tests::create_file_bind_req;
    use crate::requests::image::tests::create_image_req;
    use crate::requests::network::tests::create_network_req;
    use crate::requests::network_options::tests::create_network_options_req;
    use crate::requests::volume::tests::create_volume_req;

    async fn find_network_options(store: &StateStore, id: Uuid) -> Option<NetworkOptions> {
        store
            .handle
            .for_read(move |reader| {
                NetworkOptions::find_id(&SqlUuid::new(id))
                    .first::<NetworkOptions>(reader)
                    .optional()
                    .map_err(HandleError::Query)
            })
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn should_store() {
        let tmp = TempDir::with_prefix("store_network_options").unwrap();
        let db_file = tmp.path().join("state.db");
        let db_file = db_file.to_str().unwrap();

        let handle = db::Handle::open(db_file).await.unwrap();
        let store = StateStore::new(handle);

        let network_options_id = Uuid::new_v4();

        let deployment_id = Uuid::new_v4();

        let image = create_image_req(deployment_id);
        let network = create_network_req(deployment_id);
        let volume = create_volume_req(deployment_id);
        let device_mapping = create_device_mapping_req(deployment_id);

        let device_request = create_device_request(deployment_id);
        let file_bind = create_file_bind_req(deployment_id);
        let env_file = create_env_file_req(deployment_id);
        let container = create_container_req(
            deployment_id,
            &image,
            &volume,
            &network,
            &device_mapping,
            &device_request,
            //&network_options,
            &file_bind,
            &env_file,
        );
        let network_options = create_network_options_req(
            deployment_id,
            Uuid::from(container.id),
            Uuid::from(network.id),
        );
        let deployment = CreateDeployment {
            id: ReqUuid(deployment_id),
            containers: VecReqUuid(vec![container.id]),
        };
        let network_options = CreateNetworkOptions {
            id: ReqUuid(network_options_id),
            deployment_id: ReqUuid(deployment_id),
            container_id: container.id,
            network_id: network.id,
            ipv4_address: None,
            ipv6_address: None,
            link_local_ips: None,
            links: None,
            mac_address: None,
            aliases: None,
            driver_opt_keys: None,
            driver_opt_values: None,
            gw_priority: None,
            gateway: None,
            ip_address: None,
            ip_prefix_len: None,
            ipv6_gateway: None,
            global_ipv6_address: None,
            global_ipv6_prefix_len: None,
            dns_names: None,
        };
        let network_id = network.id;
        let container_id = container.id;
        store.create_image(image).await.unwrap();
        store.create_volume(volume).await.unwrap();
        store.create_network(network).await.unwrap();
        store.create_device_mapping(device_mapping).await.unwrap();
        store.create_device_request(device_request).await.unwrap();
        store.create_file_bind(file_bind).await.unwrap();
        store.create_env_file(env_file).await.unwrap();
        store.create_deployment(deployment).await.unwrap();
        store.create_container(Box::new(container)).await.unwrap();
        store.create_network_options(network_options).await.unwrap();

        let res = find_network_options(&store, network_options_id)
            .await
            .unwrap();

        let exp = NetworkOptions {
            id: SqlUuid::new(network_options_id),
            container_id: SqlUuid::new(Uuid::from(container_id)),
            network_id: SqlUuid::new(Uuid::from(network_id)),
            status: NetworkOptionsStatus::default(),
            ipv4_address: None,
            ipv6_address: None,
            link_local_ips: None,
            links: None,
            mac_address: None,
            aliases: None,
            driver_opt_keys: None,
            driver_opt_values: None,
            gw_priority: None,
            gateway: None,
            ip_address: None,
            ip_prefix_len: None,
            ipv6_gateway: None,
            global_ipv6_address: None,
            global_ipv6_prefix_len: None,
            dns_names: None,
        };

        assert_eq!(res, exp);
    }

    #[tokio::test]
    async fn should_update() {
        let tmp = TempDir::with_prefix("update_network_options").unwrap();
        let db_file = tmp.path().join("state.db");
        let db_file = db_file.to_str().unwrap();

        let handle = db::Handle::open(db_file).await.unwrap();
        let store = StateStore::new(handle);

        let network_options_id = Uuid::new_v4();

        let deployment_id = Uuid::new_v4();

        let image = create_image_req(deployment_id);
        let network = create_network_req(deployment_id);
        let volume = create_volume_req(deployment_id);
        let device_mapping = create_device_mapping_req(deployment_id);

        let device_request = create_device_request(deployment_id);
        let file_bind = create_file_bind_req(deployment_id);
        let env_file = create_env_file_req(deployment_id);
        let container = create_container_req(
            deployment_id,
            &image,
            &volume,
            &network,
            &device_mapping,
            &device_request,
            //&network_options,
            &file_bind,
            &env_file,
        );
        let deployment = CreateDeployment {
            id: ReqUuid(deployment_id),
            containers: VecReqUuid(vec![container.id]),
        };
        let network_options = CreateNetworkOptions {
            id: ReqUuid(network_options_id),
            deployment_id: ReqUuid(deployment_id),
            container_id: container.id,
            network_id: network.id,
            ipv4_address: None,
            ipv6_address: None,
            link_local_ips: None,
            links: None,
            mac_address: None,
            aliases: None,
            driver_opt_keys: None,
            driver_opt_values: None,
            gw_priority: None,
            gateway: None,
            ip_address: None,
            ip_prefix_len: None,
            ipv6_gateway: None,
            global_ipv6_address: None,
            global_ipv6_prefix_len: None,
            dns_names: None,
        };

        let network_id = network.id;
        let container_id = container.id;
        store.create_image(image).await.unwrap();
        store.create_volume(volume).await.unwrap();
        store.create_network(network).await.unwrap();
        store.create_device_mapping(device_mapping).await.unwrap();
        store.create_device_request(device_request).await.unwrap();
        store.create_file_bind(file_bind).await.unwrap();
        store.create_env_file(env_file).await.unwrap();
        store.create_deployment(deployment).await.unwrap();
        store.create_container(Box::new(container)).await.unwrap();
        store.create_network_options(network_options).await.unwrap();

        store
            .update_network_options_status(network_options_id, NetworkOptionsStatus::Received)
            .await
            .unwrap();

        let res = find_network_options(&store, network_options_id)
            .await
            .unwrap();

        let exp = NetworkOptions {
            id: SqlUuid::new(network_options_id),
            container_id: SqlUuid::new(Uuid::from(container_id)),
            network_id: SqlUuid::new(Uuid::from(network_id)),
            status: NetworkOptionsStatus::Received,
            ipv4_address: None,
            ipv6_address: None,
            link_local_ips: None,
            links: None,
            mac_address: None,
            aliases: None,
            driver_opt_keys: None,
            driver_opt_values: None,
            gw_priority: None,
            gateway: None,
            ip_address: None,
            ip_prefix_len: None,
            ipv6_gateway: None,
            global_ipv6_address: None,
            global_ipv6_prefix_len: None,
            dns_names: None,
        };

        assert_eq!(res, exp);
    }
}
