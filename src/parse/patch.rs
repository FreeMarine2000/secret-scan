pub fn parse_hunk_header(line: &str)->Option<(u32,u32,u32,u32)>{
  let rest = line.strip_prefix("@@ -")?;
  let (ranges, _) = rest.split_once(" @@")?;
  let (old, new)=ranges.split_once(" +")?;
   let(old_start,old_count)=parse_range(old)?;
   let(new_start,new_count)=parse_range(new)?;
   Some((old_start,old_count,new_start,new_count))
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
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_form() {
        assert_eq!(parse_hunk_header("@@ -2,2 +2,27 @@ mod model;"), Some((2, 2, 2, 27)));
    }
    #[test]
    fn new_count_omitted() {
    assert_eq!(parse_hunk_header("@@ -11,0 +12 @@ enum Cmd {"), Some((11, 0, 12, 1)));
}
#[test]
   fn old_count_omitted_pure_delete() {
    assert_eq!(parse_hunk_header("@@ -21 +21,0 @@ fn main()"), Some((21, 1, 21, 0)));
}
#[test]
   fn garbage() {
    assert_eq!(parse_hunk_header("@@ garbage @@"), None);
}
#[test]
   fn commit_marker() {
    assert_eq!(parse_hunk_header("@@COMMIT@@abc"), None);
}
#[test]
fn non_numeric() {
    assert_eq!(parse_hunk_header("@@ -x,1 +2 @@"), None);
}

}