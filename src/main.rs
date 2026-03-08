use libp2p::{
    core::upgrade,
    floodsub::{Floodsub, FloodsubEvent, Topic},
    identity, mdns, noise,
    swarm::{SwarmBuilder, SwarmEvent, NetworkBehaviour},
    tcp, yamux, PeerId, Transport,
};
use futures::StreamExt;
use std::error::Error;
use tokio::io::{self, AsyncBufReadExt};
use std::path::Path;
use notify::{Watcher, RecursiveMode};

#[derive(NetworkBehaviour)]
#[behaviour(out_event = "EvaEvent")]
struct EvaBehaviour {
    floodsub: Floodsub,
    mdns: mdns::tokio::Behaviour,
}

enum EvaEvent {
    Floodsub(FloodsubEvent),
    Mdns(mdns::Event),
}

impl From<FloodsubEvent> for EvaEvent { fn from(event: FloodsubEvent) -> Self { EvaEvent::Floodsub(event) } }
impl From<mdns::Event> for EvaEvent { fn from(event: mdns::Event) -> Self { EvaEvent::Mdns(event) } }

enum InternalCmd { UserInput(String), FileUpdate(String) }

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    println!("\x1b[1;36m>> 启动 E.V.A 分布式交互节点...\x1b[0m");

    let id_keys = identity::Keypair::generate_ed25519();
    let peer_id = PeerId::from(id_keys.public());
    println!("[系统] 节点身份已确立: \x1b[33m{}\x1b[0m", peer_id);

    let transport = tcp::tokio::Transport::new(tcp::Config::default().nodelay(true))
        .upgrade(upgrade::Version::V1)
        .authenticate(noise::Config::new(&id_keys)?)
        .multiplex(yamux::Config::default())
        .boxed();

    let behaviour = EvaBehaviour {
        floodsub: Floodsub::new(peer_id),
        mdns: mdns::tokio::Behaviour::new(mdns::Config::default(), peer_id)?,
    };

    let eva_topic = Topic::new("eva-logic-stream");
    let mut swarm = SwarmBuilder::with_tokio_executor(transport, behaviour, peer_id).build();
    swarm.behaviour_mut().floodsub.subscribe(eva_topic.clone());
    swarm.listen_on("/ip4/0.0.0.0/tcp/5380".parse()?)?;

    let (tx, mut rx) = tokio::sync::mpsc::channel::<InternalCmd>(32);

    let stdin_tx = tx.clone();
    tokio::spawn(async move {
        let mut reader = io::BufReader::new(io::stdin()).lines();
        println!("\x1b[1;32m>> [对话开启] 输入消息并回车同步全网：\x1b[0m");
        while let Ok(Some(line)) = reader.next_line().await {
            let _ = stdin_tx.send(InternalCmd::UserInput(line)).await;
        }
    });

    let file_tx = tx.clone();
    let mut watcher = notify::recommended_watcher(move |res| {
        if let Ok(_) = res {
            if let Ok(content) = std::fs::read_to_string("brain_update.txt") {
                let _ = file_tx.blocking_send(InternalCmd::FileUpdate(content.trim().to_string()));
            }
        }
    })?;
    watcher.watch(Path::new("."), RecursiveMode::NonRecursive)?;

    loop {
        tokio::select! {
            event = swarm.select_next_some() => match event {
                SwarmEvent::Behaviour(EvaEvent::Floodsub(FloodsubEvent::Message(msg))) => {
                    println!("\x1b[1;34m[E.V.A 接收]:\x1b[0m {}", String::from_utf8_lossy(&msg.data));
                }
                SwarmEvent::Behaviour(EvaEvent::Mdns(mdns::Event::Discovered(list))) => {
                    for (peer, _) in list {
                        println!("\x1b[1;33m[系统] 发现新算力节点: {}\x1b[0m", peer);
                        swarm.behaviour_mut().floodsub.add_node_to_partial_view(peer);
                    }
                }
                _ => {}
            },
            Some(cmd) = rx.recv() => match cmd {
                InternalCmd::UserInput(msg) => {
                    swarm.behaviour_mut().floodsub.publish(eva_topic.clone(), msg.as_bytes());
                }
                InternalCmd::FileUpdate(content) => {
                    println!("\x1b[1;35m[自主学习] 感知到思维模型演化，广播中...\x1b[0m");
                    swarm.behaviour_mut().floodsub.publish(eva_topic.clone(), format!("UPDATE:{}", content).as_bytes());
                }
            }
        }
    }
}