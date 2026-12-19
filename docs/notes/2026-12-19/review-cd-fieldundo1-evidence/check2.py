from custom import *
for side in ['head','base']:
 setup(side)
 text=v.read_text().replace('if i==0 {','if false {').replace('v.send(key(KeyCode::KeyA,primary(false)));v.send(text("19"));','v.send(key(KeyCode::KeyA,primary(false)));v.send(text("19"));assert_eq!(v.input.text(),"19");').replace('v.app.command(&mut v.cx,Command::Pick(Some(sk),false));','click(&mut v.app,&mut v.cx,sk,false,false,1);').replace('v.app.command(&mut v.cx,Command::Pick(Some(stock),false));','click(&mut v.app,&mut v.cx,stock,false,false,1);')
 v.write_text(text+(root/'replay.rs').read_text()+(root/'specific.rs').read_text())
 run('isolated-'+side,'cd_matrix','cd_placement','cd_replay','cd_specific','cd_forms')
