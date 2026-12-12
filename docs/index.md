---
# https://vitepress.dev/reference/default-theme-home-page
layout: home

hero:
  name: "Rust is Like C#"
  text: "A Backend Guide"
  image:
    src: /favicon.svg
    alt: Rust and C# logos
  tagline: If you already know Rust, learning C# is easier than you think!  This guide maps modern Rust (Cargo, Tokio, Serde, Axum, Actix Web, SQLx) to C# 15 and .NET 11.
  actions:
    - theme: brand
      text: Intro and Motivation
      link: /pages/intro-and-motivation
    - theme: alt
      text: Start with the Basics
      link: /pages/basics/variables
    - theme: alt
      text: Deep Dive
      link: /pages/intermediate/databases-and-orms

features:
  - title: Familiar Type Discipline, Less Ceremony
    details: Strong static types, generics, pattern matching, iterator pipelines, async/await, and C# 15 unions feel right at home from Rust -- without fighting lifetimes on CRUD business logic.
  - title: Fast Builds & Inner Loop
    details: NuGet ships precompiled assemblies and dotnet builds IL in about a second.  Spend your engineering budget on features instead of waiting on a cold Cargo rebuild.
  - title: Near-Native Runtime, Tiny Footprint
    details: Rust still wins peak HttpArena throughput and RAM, and .NET lands right behind it -- serving 1.3M+ req/s on baseline and 145 MiB at 10K req/s with zero tuning.
  - title: Batteries Included
    details: HTTP (Kestrel), DI, OpenAPI, logging, auth, JSON, and a first-party ORM (EF Core) ship from Microsoft instead of assembling eight community crates.
---
