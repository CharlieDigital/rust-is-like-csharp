diesel::table! {
    runners (id) {
        id -> Integer,
        name -> Text,
        email -> Text,
        country -> Text,
        years_of_experience -> Integer,
    }
}

diesel::table! {
    races (id) {
        id -> Integer,
        name -> Text,
        date -> Text,
        distance_km -> Double,
    }
}

diesel::table! {
    race_results (id) {
        id -> Integer,
        runner_id -> Integer,
        race_id -> Integer,
        bib_number -> Integer,
        position -> Integer,
        time_seconds -> Integer,
    }
}

diesel::joinable!(race_results -> runners (runner_id));
diesel::joinable!(race_results -> races (race_id));
diesel::allow_tables_to_appear_in_same_query!(runners, races, race_results);
