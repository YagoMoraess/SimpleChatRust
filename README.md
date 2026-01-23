# SimpleChatGuiInRust

Um exemplo simples de chat em Rust com cliente de terminal e cliente GUI (eframe/egui).

## Estrutura

- `src/bin/server.rs` - servidor TCP simples que repassa mensagens entre clientes e envia lista de usuários.
- `src/bin/client.rs` - cliente de terminal (linha de comando).
- `src/bin/gui_client.rs` - cliente com interface gráfica usando `eframe`/`egui`.

## Dependências

Veja `Cargo.toml` para dependências necessárias. Para instalar o Rust: https://www.rust-lang.org/tools/install

## Como compilar

No diretório do projeto:

```bash
cargo build --release
```

Executáveis (após build): `target/debug/server`, `target/debug/client`, `target/debug/gui_client`.

## Como rodar

Rodar servidor:

```bash
cargo run --bin server
```

Cliente de terminal (conecta a 127.0.0.1:4000 por padrão):

```bash
cargo run --bin client
```

Cliente GUI:

```bash
cargo run --bin gui_client
```


## Tela do chat 
![Short description](src/Images/ClientGui.png)