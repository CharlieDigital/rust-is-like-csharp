import { defineConfig } from "vitepress";
import llmstxtPlugin from "vitepress-plugin-llmstxt";

// https://vitepress.dev/reference/site-config
export default defineConfig({
  title: "Rust is Like C#",
  description:
    "A guide for backend devs. If you already know Rust, learning C# is easier than you think! This guide maps modern Rust (Cargo, Tokio, Serde, Axum, Actix Web, SQLx) to C# 15 and .NET 11.",
  sitemap: {
    hostname: "https://rust-is-like-csharp.chrlschn.dev",
  },
  vite: {
    plugins: [
      llmstxtPlugin({
        hostname: "https://rust-is-like-csharp.chrlschn.dev",
      }),
    ],
  },
  head: [
    ["link", { rel: "icon", type: "image/svg+xml", href: "/favicon.svg" }],
    ["link", { rel: "icon", type: "image/png", sizes: "32x32", href: "/favicon-32.png" }],
    [
      "meta",
      {
        property: "og:image",
        content:
          "https://rust-is-like-csharp.chrlschn.dev/rust-csharp.png",
      },
    ],
    [
      "meta",
      {
        property: "twitter:image",
        content:
          "https://rust-is-like-csharp.chrlschn.dev/rust-csharp.png",
      },
    ],
  ],
  themeConfig: {
    logo: "/csharp-logo.png",

    nav: [
      { text: "Home", link: "/" },
      { text: "Intro", link: "/pages/intro-and-motivation" },
      {
        text: "TypeScript Edition",
        link: "https://typescript-is-like-csharp.chrlschn.dev/",
      },
      {
        text: "Python Edition",
        link: "https://python-is-like-csharp.chrlschn.dev/",
      },
      { text: "About", link: "https://www.linkedin.com/in/charlescchen/" },
    ],

    editLink: {
      pattern:
        "https://github.com/CharlieDigital/rust-is-like-csharp/blob/main/docs/:path",
    },

    sidebar: [
      {
        text: "Guide",
        items: [
          { text: "Intro and Motivation", link: "/pages/intro-and-motivation" },
          {
            text: "C# for the AI Age",
            link: "/pages/csharp-for-the-ai-age",
          },
          { text: "Getting Started", link: "/pages/getting-started" },
          {
            text: "Basics",
            collapsed: true,
            items: [
              { text: "Variables", link: "/pages/basics/variables" },
              { text: "Types", link: "/pages/basics/types" },
              { text: "Option vs Nulls", link: "/pages/basics/nulls" },
              { text: "Strings", link: "/pages/basics/strings" },
              { text: "Enums", link: "/pages/basics/enums" },
              { text: "Collections", link: "/pages/basics/collections" },
              { text: "Error Handling", link: "/pages/basics/error-handling" },
              { text: "Conditionals", link: "/pages/basics/conditionals" },
              { text: "Iteration", link: "/pages/basics/iteration" },
              { text: "Comments", link: "/pages/basics/comments" },
              { text: "Functions & Closures", link: "/pages/basics/functions" },
              { text: "Structs, Traits & Classes", link: "/pages/basics/classes" },
              {
                text: "Unions and Closed Hierarchies",
                link: "/pages/basics/unions-and-closed-hierarchies",
              },
              {
                text: "Destructuring and Spread",
                link: "/pages/basics/destructuring-spread",
              },
              { text: "Generics", link: "/pages/basics/generics" },
              { text: "Async/Await", link: "/pages/basics/async-await" },
              { text: "Crates vs Projects", link: "/pages/basics/projects" },
              {
                text: "use vs using",
                link: "/pages/basics/import-vs-using",
              },
              { text: "CLI and Tooling", link: "/pages/basics/cli-tooling" },
            ],
          },
          {
            text: "Intermediate",
            collapsed: true,
            items: [
              { text: "Iterators vs LINQ", link: "/pages/intermediate/linq" },
              { text: "Tuples", link: "/pages/intermediate/tuples" },
              {
                text: "Extension Traits & Methods",
                link: "/pages/intermediate/extension-methods",
              },
              {
                text: "Iterators and Enumerables",
                link: "/pages/intermediate/iterators-enumerables",
              },
              {
                text: "Unit Testing",
                link: "/pages/intermediate/unit-testing",
              },
              {
                text: "Axum vs Minimal API",
                link: "/pages/intermediate/axum-vs-minimal-api",
              },
              {
                text: "Actix Web vs Controller API",
                link: "/pages/intermediate/actix-vs-controller-api",
              },
              {
                text: "Attributes & Macros",
                link: "/pages/intermediate/decorators-vs-attributes",
              },
              {
                text: "Databases and ORMs",
                link: "/pages/intermediate/databases-and-orms",
              },
            ],
          },
          {
            text: "Advanced",
            collapsed: true,
            items: [
              {
                text: "Streams & Generators",
                link: "/pages/advanced/generators-yield",
              },
              {
                text: "JSON Serialization",
                link: "/pages/advanced/json-serialization",
              },
              { text: "Reflection", link: "/pages/advanced/reflection" },
              { text: "Channels", link: "/pages/advanced/channels" },
              {
                text: "Proc Macros vs Roslyn",
                link: "/pages/advanced/source-generation-roslyn",
              },
            ],
          },
          {
            text: "Ergonomics",
            collapsed: true,
            items: [
              {
                text: "Match vs Switch Expression",
                link: "/pages/bonus/switch-expression",
              },
              { text: "Partial Classes", link: "/pages/bonus/partial-classes" },
              { text: "🚧 Global Using", link: "/pages/bonus/global-usings" },
            ],
          },
          {
            text: "How Do I...",
            collapsed: true,
            items: [
              {
                text: "Set up Formatters & Linters?",
                link: "/pages/how-to/code-formatting",
              },
              {
                text: "Interface with the Backend?",
                link: "/pages/how-to/openapi-bindings",
              },
              {
                text: "🚧 Build for Other Platforms?",
                link: "/pages/how-to/cross-platform-build",
              },
              {
                text: "🚧 Find Useful Packages?",
                link: "/pages/how-to/find-useful-packages",
              },
            ],
          },
        ],
      },
    ],

    socialLinks: [
      {
        icon: "github",
        link: "https://github.com/CharlieDigital/rust-is-like-csharp",
      },
    ],
  },
});
