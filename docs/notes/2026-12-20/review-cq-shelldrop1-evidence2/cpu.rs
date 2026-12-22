fn cpu()->(i64,i64) {
    unsafe extern "C" {fn getrusage(who:i32, usage:*mut i64)->i32;}
    let mut buf=[0i64;64];
    assert_eq!(unsafe{getrusage(0,buf.as_mut_ptr())},0);
    (buf[0]*1000000+buf[1] as u32 as i64,buf[2]*1000000+buf[3] as u32 as i64)
}
struct Clock((i64,i64));
impl Drop for Clock {fn drop(&mut self){
    let (u,s)=cpu();
    eprintln!("CPU\t{}\t{}",u-self.0.0,s-self.0.1);
}}
