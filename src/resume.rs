use axum::body::Bytes;
use quick_xml::{events::Event, Reader};
use regex::Regex;
use serde::Serialize;
use std::{io::{Cursor,Read}, process::Stdio, sync::LazyLock, time::Duration};
use tokio::{io::{AsyncReadExt,AsyncWriteExt}, process::Command, time::timeout};

#[derive(Debug,Serialize)]
pub struct Profile{
    pub skills:Vec<&'static str>,
    pub years:Option<u64>,
    pub degrees:Vec<&'static str>,
}

const LIMIT:usize=2_000_000;
const INVALID:&str="I couldn’t read that file. Attach a text-based PDF or DOCX résumé up to 4 MB.";
const SKILLS:&[&str]=&["Python","JavaScript","TypeScript","React","Angular","Vue","Node.js","Next.js","FastAPI","Django","Flask","Java","Spring Boot","C++","C#","Rust","Go","SQL","PostgreSQL","MongoDB","Redis","AWS","Azure","GCP","Docker","Kubernetes","Git","Linux","Excel","Power BI","Tableau","Spark","Pandas","NumPy","PyTorch","TensorFlow","Scikit-learn","Computer Vision","NLP","Machine Learning","Deep Learning","Data Science","LLM","RAG","LangChain","MCP","MLOps","Airflow","Kafka","GraphQL","HTML","CSS","Swift","Kotlin","Flutter","Figma","Salesforce","Snowflake","Databricks"];
static EXPERIENCE:LazyLock<Regex>=LazyLock::new(||Regex::new(r"(?i)\b([0-9]{1,2})(?:\s*[-–]\s*\d+)?\s*\+?\s*(?:years?|yrs?)\b").unwrap());

fn terms(s:&str)->String{
    let text=s.to_lowercase().replace("node.js","nodejs").replace("next.js","nextjs")
        .replace("react.js","react").replace("reactjs","react").replace("postgresql","postgres")
        .replace("golang","go").replace("llms","llm").replace("large language models","llm")
        .replace("retrieval-augmented generation","rag");
    format!(" {} ",text.split(|c:char|!c.is_alphanumeric() && !matches!(c,'+'|'#'|'-'))
        .filter(|v|!v.is_empty()).collect::<Vec<_>>().join(" "))
}

pub fn skills(text:&str)->Vec<&'static str>{
    let t=terms(text);
    SKILLS.iter().copied().filter(|s|{
        if *s=="Go" && !text.contains("Go") && !text.to_lowercase().contains("golang") {return false}
        t.contains(&terms(s))
    }).collect()
}

pub fn years(text:&str)->Option<u64>{
    EXPERIENCE.captures_iter(text).filter_map(|v|v[1].parse().ok()).filter(|n| *n<=60).max()
}

fn profile(text:&str)->Profile{
    let t=terms(&text.replace('.',""));
    let qualifications=[
        ("B.Tech",&["btech","b tech","bachelor of technology"][..]),
        ("B.E.",&["bachelor of engineering","b e"][..]),
        ("B.Sc",&["bsc","bachelor of science"][..]),
        ("BCA",&["bca","bachelor of computer applications"][..]),
        ("M.Tech",&["mtech","master of technology"][..]),
        ("M.Sc",&["msc","master of science"][..]),
        ("MCA",&["mca","master of computer applications"][..]),
        ("MBA",&["mba","master of business administration"][..]),
        ("PhD",&["phd","doctor of philosophy"][..]),
    ];
    let degrees=qualifications.into_iter().filter(|(_,aliases)|aliases.iter().any(|s|t.contains(&format!(" {s} "))))
        .map(|(name,_)|name).collect();
    Profile{skills:skills(text),degrees,years:years(text)}
}

fn word(bytes:Bytes)->Option<String>{
    let mut archive=zip::ZipArchive::new(Cursor::new(bytes)).ok()?;
    if archive.len()>350 || archive.by_name("word/vbaProject.bin").is_ok(){return None}
    let file=archive.by_name("word/document.xml").ok()?;
    if file.size()>LIMIT as u64{return None}
    let mut xml=String::new();
    file.take((LIMIT+1) as u64).read_to_string(&mut xml).ok()?;
    if xml.len()>LIMIT{return None}
    let mut reader=Reader::from_str(&xml);
    let mut text=String::new();
    let mut ink=false;
    loop{
        match reader.read_event().ok()?{
            Event::Start(e) if e.local_name().as_ref()==b"t"=>ink=true,
            Event::Text(t) if ink=>text.push_str(&t.decode().ok()?),
            Event::End(e) if e.local_name().as_ref()==b"t"=>ink=false,
            Event::End(e) if e.local_name().as_ref()==b"p"=>text.push('\n'),
            Event::Empty(e) if matches!(e.local_name().as_ref(),b"tab"|b"br")=>text.push(' '),
            Event::DocType(_)=>return None,
            Event::Eof=>break,
            _=>{}
        }
    }
    Some(text)
}

async fn pdf(bytes:Bytes)->Option<String>{
    // Xpdf (shipped with some Windows tools) cannot read PDF bytes from stdin.
    // Pin a trusted Poppler executable on mixed installations. Never write uploads to disk.
    let tool=match std::env::var_os("PDFTOTEXT_BIN") {
        Some(path) if std::path::Path::new(&path).is_absolute()=>path,
        Some(_)=>return None,
        None=>"pdftotext".into(),
    };
    let mut child=Command::new(tool).args(["-f","1","-l","12","-enc","UTF-8","-","-"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .env_clear().kill_on_drop(true).spawn().ok()?;
    let mut input=child.stdin.take()?;
    let mut output=child.stdout.take()?.take(256*1024);
    let mut text=String::new();
    let send=async move {input.write_all(&bytes).await};
    tokio::try_join!(send,output.read_to_string(&mut text)).ok()?;
    if text.len()>=256*1024 || !child.wait().await.ok()?.success(){return None}
    Some(text)
}

pub async fn extract(bytes:Bytes)->Result<Profile,&'static str>{
    let text=if bytes.starts_with(b"%PDF-"){
        timeout(Duration::from_secs(6),pdf(bytes)).await.ok().flatten()
    }else if bytes.starts_with(b"PK\x03\x04"){
        tokio::task::spawn_blocking(move||word(bytes)).await.ok().flatten()
    }else{None}.ok_or(INVALID)?;
    if text.trim().len()<18 {return Err(INVALID)}
    let p=profile(&text);
    if p.skills.is_empty() && p.degrees.is_empty() && p.years.is_none(){
        return Err("I couldn’t identify qualifications or skills. Try a text-based file or search by job title.")
    }
    Ok(p)
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn extracts_professional_details_only(){
        let p=profile("A. Example example@example.org B.Tech with 3+ years. JavaScript, React.js, C++, PostgreSQL.");
        assert_eq!(p.skills,["JavaScript","React","C++","PostgreSQL"]);
        assert_eq!(p.degrees,["B.Tech"]);
        assert_eq!(p.years,Some(3));
        assert!(!serde_json::to_string(&p).unwrap().contains("example"));
    }
    #[tokio::test]
    async fn rejects_disguised_upload(){
        assert!(extract(Bytes::from_static(b"PK\x03\x04not a document")).await.is_err());
    }
}