//! The price of a game that is not wished: two questions to ITAD, and nothing
//! kept. The use case takes no database, thus these tests need none: what it
//! cannot reach, it cannot write.

use gamelibrarymanager_lib::commands::lookup::price_for_title_with;
use gamelibrarymanager_lib::testing::AppError;
use metadata::ItadClient;
use metadata::itad::ItadCredentials;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

const GLOAM: &str = "018d937f-0e3f-72d4-a1a2-6d0e0b0f9e01";

fn credentials() -> ItadCredentials {
    ItadCredentials {
        key: "a-key".to_owned(),
        country: "ES".to_owned(),
    }
}

fn client(server: &MockServer) -> ItadClient {
    ItadClient::new(reqwest::Client::new()).with_base(server.uri())
}

fn found(id: &str, slug: &str, title: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(
        format!(
            r#"{{"found":true,"game":{{"id":"{id}","slug":"{slug}","title":"{title}","type":"game"}}}}"#
        ),
        "application/json",
    )
}

fn sold(id: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(
        format!(
            r#"[{{"id":"{id}",
                  "historyLow":{{"all":{{"amount":19.99,"amountInt":1999,"currency":"EUR"}},
                                 "y1":{{"amount":27.99,"amountInt":2799,"currency":"EUR"}},
                                 "m3":null}},
                  "deals":[{{"shop":{{"id":61,"name":"Keyhouse"}},
                             "price":{{"amount":39.99,"amountInt":3999,"currency":"EUR"}},
                             "regular":{{"amount":39.99,"amountInt":3999,"currency":"EUR"}},
                             "cut":0,
                             "url":"https://example.test/gloam"}}]}}]"#
        ),
        "application/json",
    )
}

#[tokio::test]
async fn a_title_asks_two_questions_and_gives_the_prices() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/games/lookup/v1"))
        .and(query_param("title", "Gloam Atlas"))
        .respond_with(found(GLOAM, "gloam-atlas", "Gloam Atlas"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/games/prices/v3"))
        .and(query_param("country", "ES"))
        .respond_with(sold(GLOAM))
        .expect(1)
        .mount(&server)
        .await;

    let lookup = price_for_title_with(&client(&server), &credentials(), "Gloam Atlas", None)
        .await
        .expect("ITAD answers")
        .expect("ITAD knows the game");

    assert_eq!(lookup.game.title, "Gloam Atlas");
    let prices = lookup.prices.expect("a shop sells it");
    assert_eq!(prices.low_all_time.map(|low| low.cents), Some(1999));
    assert_eq!(prices.deals[0].price.cents, 3999);
    assert_eq!(prices.deals[0].shop, "Keyhouse");
}

#[tokio::test]
async fn an_appid_asks_by_appid_and_not_by_title() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/games/lookup/v1"))
        .and(query_param("appid", "1145360"))
        .respond_with(found(GLOAM, "orchard-signal", "Orchard Signal"))
        .expect(1)
        .mount(&server)
        .await;
    // A question by title would come here, and it must not come.
    Mock::given(method("GET"))
        .and(path("/games/lookup/v1"))
        .and(query_param("title", "Orchard Signal"))
        .respond_with(found("other", "other", "Other"))
        .expect(0)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/games/prices/v3"))
        .respond_with(sold(GLOAM))
        .expect(1)
        .mount(&server)
        .await;

    let lookup = price_for_title_with(
        &client(&server),
        &credentials(),
        "Orchard Signal",
        Some("1145360"),
    )
    .await
    .expect("ITAD answers")
    .expect("ITAD knows the appid");

    assert_eq!(lookup.game.slug, "orchard-signal");
}

#[tokio::test]
async fn a_title_that_itad_does_not_know_gives_none_after_one_request() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/games/lookup/v1"))
        .respond_with(
            ResponseTemplate::new(200).set_body_raw(r#"{"found":false}"#, "application/json"),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/games/prices/v3"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("[]", "application/json"))
        .expect(0)
        .mount(&server)
        .await;

    let lookup = price_for_title_with(&client(&server), &credentials(), "Nothing Like It", None)
        .await
        .expect("an unknown title is an answer");

    assert_eq!(lookup, None);
}

#[tokio::test]
async fn a_game_that_nobody_sells_gives_the_game_with_no_prices() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/games/lookup/v1"))
        .respond_with(found(GLOAM, "gloam-atlas", "Gloam Atlas"))
        .mount(&server)
        .await;
    // ITAD leaves out of its answer a game that nobody sells.
    Mock::given(method("POST"))
        .and(path("/games/prices/v3"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("[]", "application/json"))
        .expect(1)
        .mount(&server)
        .await;

    let lookup = price_for_title_with(&client(&server), &credentials(), "Gloam Atlas", None)
        .await
        .expect("ITAD answers")
        .expect("ITAD knows the game");

    assert_eq!(lookup.game.id, GLOAM);
    assert_eq!(lookup.prices, None);
}

#[tokio::test]
async fn a_refused_key_is_an_error_and_not_none() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/games/lookup/v1"))
        .respond_with(ResponseTemplate::new(403))
        .mount(&server)
        .await;

    let result = price_for_title_with(&client(&server), &credentials(), "Gloam Atlas", None).await;

    assert!(
        matches!(result, Err(AppError::Metadata(_))),
        "a refused key must say so, not look like an unknown game: {result:?}"
    );
}
