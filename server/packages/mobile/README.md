# Cumster Mobile Operator Shell

The `mobile` crate provides the Dioxus Mobile build target for the operator dashboard, supporting both Android and iOS devices.

## Current Setup & Navigation

* **Mobile-Specific Router:** Defines a mobile-friendly router configuration mapping simple routes to responsive Views (`Home`, `Blog`) to demonstrate mobile layout structures.
* **Mobile Navigation Wrapper (`MobileNavbar`):** Adapts the shared `Navbar` component from the `ui` crate into a responsive mobile-friendly wrapper.
* **Global Theme Compliance:** Imports `PremiumStyles` from the shared `ui` package to ensure full color, font, and button stylistic synchronization across desktop and mobile.

## Structure

```text
mobile/
├── src/
│   ├── main.rs      # Bootstraps Dioxus Mobile app and defines mobile routes
│   └── views/       # Mobile-specific pages
│       ├── mod.rs   # Views module definitions
│       ├── home.rs  # Home page component importing shared `Hero` layout
│       └── blog.rs  # Dynamic URL param testing view
└── Cargo.toml       # Mobile platform dependencies
```

## Running the Mobile App

To run and preview the mobile app interface, utilize the Dioxus CLI specifying your platform target (Android or iOS):

```bash
# Preview on Android
dx serve --platform android

# Preview on iOS
dx serve --platform ios
```