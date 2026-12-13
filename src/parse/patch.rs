pub fn parse_hunk_header(line: &str)->Option<(u32,u32,u32,u32)>{
  
}
fn parse_range(s:&str)->Option<(u32,u32)>{
    match s.split_once(',') {
        Some((start,count))=>{
            let start = start.parse::<u32>().ok()?;
            let count= count.parse::<u32>().ok()?;
            Some((start,count))
        }
        None=>{
            let start=s.parse::<u32>().ok()?;
            Some((start,1))
        }
    }
}