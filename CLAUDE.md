# CLAUDE.md - Development Guidelines

## Project Overview

**Stalwart Webmail** is a client-side rendered (CSR) web application built with:

- **Leptos 0.8** - Reactive web framework for Rust
- **Trunk** - WASM web application bundler
- **Leptos Router** - Client-side routing
- **Leptos Meta** - Document metadata management

## Architecture

### Key Principles

1. **CSR-Only Architecture**: This is a pure client-side application. No server-side rendering (SSR) or hydration.
2. **Component-Based**: Organize code into small, reusable components.
3. **Signal-Driven Reactivity**: Use Leptos signals for state management.
4. **Modular Structure**: Separate pages and components clearly.

## Code Style Guidelines

### Best Practices

#### 1. Component Organization

- **Keep components small and focused** - Single responsibility principle
- **Place reusable components in `src/components/`**
- **Place page components in `src/pages/`**
- **Export components through `mod.rs` files**

#### 2. State Management

**Signals for Local State:**

```rust
let (value, set_value) = signal(initial_value);
```

**Context for Global State:**

```rust
// Provide at root level
provide_context(GlobalState::default());

// Consume in child components
let state = use_context::<GlobalState>()
    .expect("GlobalState context missing");
```

**Memos for Derived Values:**

```rust
let expensive_calculation = Memo::new(move |_| {
    // Complex computation based on signals
    compute_something(count.get())
});
```

#### 3. Props Design

- **Use `#[prop(default = ...)]` for optional props with defaults**
- **Use `#[prop(optional)]` for truly optional props (Option<T>)**
- **Use `#[prop(into)]` when accepting multiple types**
- **Document all props with doc comments**

#### 4. Error Handling

**Use ErrorBoundary for component errors:**

#### 5. Routing

**Define routes in `src/lib.rs`:**

```rust
<Router>
    <Routes fallback=|| view! { <NotFound /> }>
        <Route path=path!("/") view=Home />
        <Route path=path!("/about") view=About />
        <Route path=path!("/users/:id") view=UserProfile />
    </Routes>
</Router>
```

**Navigate programmatically:**

```rust
use leptos_router::hooks::use_navigate;

let navigate = use_navigate();
navigate("/path", Default::default());
```

#### 6. Styling

- **Use `public/styles.scss` for global styles**
- **Use `class` attribute for component styling**
- **Keep styles modular and component-scoped when possible**
- **Consider using CSS custom properties for theming**

## Debugging

### Console Logging

The project uses `console_log` for browser logging:

```rust
use log::{debug, info, warn, error};

info!("Application started");
debug!("Debug information: {:?}", data);
warn!("Warning message");
error!("Error occurred: {}", err);
```

### Panic Hook

Panics are automatically logged to the browser console via `console_error_panic_hook`.

### Browser DevTools

- Use browser console for Rust logs
- Inspect WASM in browser DevTools
- Use React DevTools or similar for component inspection

## Anti-Patterns to Avoid

1. **Don't mutate signals directly** - Always use setters
2. **Don't create signals inside view macros** - Create at component top level
3. **Don't use `clone()` unnecessarily** - Use `move` closures
4. **Don't create context providers inside loops** - One provider per context type
5. **Don't forget ErrorBoundary for pages** - Wrap route components

## When Adding New Features

1. **Plan the component hierarchy** - Sketch out component relationships
2. **Create necessary modules** - Add files in appropriate directories
3. **Define props and state** - Document all public interfaces
4. **Implement view logic** - Keep view code clean and readable
5. **Add error boundaries** - Protect against component failures
6. **Test in browser** - Verify functionality and performance
7. **Format code** - Run `cargo fmt` and `leptosfmt`
8. **Update documentation** - Keep this file and code comments current

---

THIS PROJECT IS TO IMPLEMENT CLIENT SIDE RENDERING WEBMAIL CLIENT FOR STALWART

- Authenticate with Stalwart server using OAuth with auto client registration
- View emails in thread style
- UI and UX design follow Gmail for now

PLEASE DON'T WRITE SUMMARY DOCUMENTS.
ALWAYS PLAN AND WRITE A DOCUMENT BEFORE IMPLEMENT A FEATURE AND WAIT FOR CONFIRMATION BEFORE START IMPL.
Document MUST be SHORT, CONCISE, TO THE POINT. Don't bloating it with formatting and emoji.
