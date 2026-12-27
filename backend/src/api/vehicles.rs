use crate::domain::access::{check_edit, Table};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::extract::{ApiJson, ApiQuery, CurrentUser};
use crate::{
    domain::{
        audit::{record, snapshot},
        maintenance_photos,
        maintenances::{self, Maintenance, MaintenanceInput},
        photos::remove_files,
        taxes::{self, DueTax, PayInput, Tax, TaxInput},
        trips::{self, Trip, TripInput},
        vehicles::{self, Vehicle, VehicleInput},
    },
    error::AppResult,
    state::AppState,
};

#[derive(Deserialize)]
pub struct ListQuery {
    active: Option<bool>,
}

pub async fn list(
    _: CurrentUser,
    State(state): State<AppState>,
    ApiQuery(q): ApiQuery<ListQuery>,
) -> AppResult<Json<Vec<Vehicle>>> {
    Ok(Json(vehicles::list(&state.pool, q.active).await?))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VehicleDetail {
    #[serde(flatten)]
    vehicle: Vehicle,
    maintenances: Vec<Maintenance>,
    taxes: Vec<Tax>,
    /// Uang jalan; only operational vehicles have any.
    trips: Vec<Trip>,
}

pub async fn get(
    _: CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<Json<VehicleDetail>> {
    let mut conn = state.pool.acquire().await?;
    let vehicle = vehicles::get(&mut conn, id).await?;
    let maintenances = maintenances::for_vehicle(&mut conn, id).await?;
    let taxes = taxes::for_vehicle(&mut conn, id).await?;
    let trips = trips::for_vehicle(&mut conn, id).await?;
    Ok(Json(VehicleDetail {
        vehicle,
        maintenances,
        taxes,
        trips,
    }))
}

pub async fn create(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    ApiJson(input): ApiJson<VehicleInput>,
) -> AppResult<(StatusCode, Json<Vehicle>)> {
    let mut tx = state.pool.begin().await?;
    let v = vehicles::create(&mut tx, me.id, input).await?;
    record(
        &mut tx,
        me.id,
        "vehicle",
        v.id,
        "create",
        None,
        Some(snapshot(&v)?),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(v)))
}

pub async fn update(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(input): ApiJson<VehicleInput>,
) -> AppResult<Json<Vehicle>> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Vehicles, id).await?;
    let before = vehicles::get(&mut tx, id).await?;
    let v = vehicles::update(&mut tx, me.id, id, input).await?;
    record(
        &mut tx,
        me.id,
        "vehicle",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&v)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(v))
}

pub async fn delete(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Vehicles, id).await?;
    let v = vehicles::delete(&mut tx, id).await?;
    record(
        &mut tx,
        me.id,
        "vehicle",
        id,
        "delete",
        Some(snapshot(&v)?),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_maintenance(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(vehicle_id): Path<i64>,
    ApiJson(input): ApiJson<MaintenanceInput>,
) -> AppResult<(StatusCode, Json<Maintenance>)> {
    let mut tx = state.pool.begin().await?;
    let m = maintenances::create(&mut tx, me.id, vehicle_id, input).await?;
    record(
        &mut tx,
        me.id,
        "maintenance",
        m.id,
        "create",
        None,
        Some(snapshot(&m)?),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(m)))
}

pub async fn update_maintenance(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(input): ApiJson<MaintenanceInput>,
) -> AppResult<Json<Maintenance>> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Maintenances, id).await?;
    let before = maintenances::get(&mut tx, id).await?;
    let m = maintenances::update(&mut tx, me.id, id, input).await?;
    record(
        &mut tx,
        me.id,
        "maintenance",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&m)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(m))
}

pub async fn delete_maintenance(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::Maintenances, id).await?;
    // Photo rows go with the maintenance (cascade); their files are removed after commit.
    let files = maintenance_photos::files_for(&mut tx, id).await?;
    let m = maintenances::delete(&mut tx, id).await?;
    record(
        &mut tx,
        me.id,
        "maintenance",
        id,
        "delete",
        Some(snapshot(&m)?),
        None,
    )
    .await?;
    tx.commit().await?;
    remove_files(state.storage.as_ref(), &files).await;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn create_tax(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(vehicle_id): Path<i64>,
    ApiJson(input): ApiJson<TaxInput>,
) -> AppResult<(StatusCode, Json<Tax>)> {
    let mut tx = state.pool.begin().await?;
    let t = taxes::create(&mut tx, me.id, vehicle_id, input).await?;
    record(
        &mut tx,
        me.id,
        "vehicle_tax",
        t.id,
        "create",
        None,
        Some(snapshot(&t)?),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(t)))
}

pub async fn update_tax(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(input): ApiJson<TaxInput>,
) -> AppResult<Json<Tax>> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::VehicleTaxes, id).await?;
    let before = taxes::get(&mut tx, id).await?;
    let t = taxes::update(&mut tx, me.id, id, input).await?;
    record(
        &mut tx,
        me.id,
        "vehicle_tax",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&t)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(t))
}

pub async fn pay_tax(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(input): ApiJson<PayInput>,
) -> AppResult<Json<Value>> {
    let mut tx = state.pool.begin().await?;
    let before = taxes::get(&mut tx, id).await?;
    // Paying a due tax is input; changing an already paid one is an edit.
    if before.paid_date.is_some() {
        check_edit(&mut tx, &me, Table::VehicleTaxes, id).await?;
    }
    let t = taxes::pay(&mut tx, me.id, id, input).await?;
    record(
        &mut tx,
        me.id,
        "vehicle_tax",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&t)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(json!({
        "tax": t,
        "suggestedNext": { "kind": t.kind, "dueDate": taxes::next_due(t.kind, t.due_date) },
    })))
}

pub async fn delete_tax(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::VehicleTaxes, id).await?;
    let t = taxes::delete(&mut tx, id).await?;
    record(
        &mut tx,
        me.id,
        "vehicle_tax",
        id,
        "delete",
        Some(snapshot(&t)?),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn due_taxes(
    _: CurrentUser,
    State(state): State<AppState>,
) -> AppResult<Json<Vec<DueTax>>> {
    Ok(Json(taxes::due(&state.pool, state.today(), None).await?))
}

pub async fn create_trip(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(vehicle_id): Path<i64>,
    ApiJson(input): ApiJson<TripInput>,
) -> AppResult<(StatusCode, Json<Trip>)> {
    let mut tx = state.pool.begin().await?;
    let t = trips::create(&mut tx, me.id, vehicle_id, input).await?;
    record(
        &mut tx,
        me.id,
        "operational_trip",
        t.id,
        "create",
        None,
        Some(snapshot(&t)?),
    )
    .await?;
    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(t)))
}

pub async fn update_trip(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    ApiJson(input): ApiJson<TripInput>,
) -> AppResult<Json<Trip>> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::OperationalTrips, id).await?;
    let before = trips::get(&mut tx, id).await?;
    let t = trips::update(&mut tx, me.id, id, input).await?;
    record(
        &mut tx,
        me.id,
        "operational_trip",
        id,
        "update",
        Some(snapshot(&before)?),
        Some(snapshot(&t)?),
    )
    .await?;
    tx.commit().await?;
    Ok(Json(t))
}

pub async fn delete_trip(
    CurrentUser(me): CurrentUser,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let mut tx = state.pool.begin().await?;
    check_edit(&mut tx, &me, Table::OperationalTrips, id).await?;
    let t = trips::delete(&mut tx, id).await?;
    record(
        &mut tx,
        me.id,
        "operational_trip",
        id,
        "delete",
        Some(snapshot(&t)?),
        None,
    )
    .await?;
    tx.commit().await?;
    Ok(StatusCode::NO_CONTENT)
}
