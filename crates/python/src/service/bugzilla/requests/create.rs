use bugbite::service::bugzilla;
use bugbite::service::bugzilla::create::Parameters;
use bugbite::traits::{Merge, RequestSend, RequestTemplate};
use indexmap::IndexMap;
use pyo3::prelude::*;
use pyo3::types::PyDict;

use crate::args::{ItemIds, StrOrList};
use crate::kwargs::Kwargs;

struct Params {
    alias: Option<StrOrList>,
    assignee: Option<String>,
    blocks: Option<ItemIds>,
    cc: Option<StrOrList>,
    component: Option<String>,
    depends: Option<ItemIds>,
    description: Option<String>,
    groups: Option<StrOrList>,
    keywords: Option<StrOrList>,
    os: Option<String>,
    platform: Option<String>,
    priority: Option<String>,
    product: Option<String>,
    qa: Option<String>,
    resolution: Option<String>,
    see_also: Option<StrOrList>,
    severity: Option<String>,
    status: Option<String>,
    summary: Option<String>,
    target: Option<String>,
    url: Option<String>,
    version: Option<String>,
    whiteboard: Option<String>,
    custom_fields: Option<IndexMap<String, String>>,
}

impl<'py> TryFrom<Kwargs<'py>> for Params {
    type Error = PyErr;

    fn try_from(mut kw: Kwargs<'py>) -> PyResult<Self> {
        Ok(Self {
            alias: kw.take("alias")?,
            assignee: kw.take("assignee")?,
            blocks: kw.take("blocks")?,
            cc: kw.take("cc")?,
            component: kw.take("component")?,
            depends: kw.take("depends")?,
            description: kw.take("description")?,
            groups: kw.take("groups")?,
            keywords: kw.take("keywords")?,
            os: kw.take("os")?,
            platform: kw.take("platform")?,
            priority: kw.take("priority")?,
            product: kw.take("product")?,
            qa: kw.take("qa")?,
            resolution: kw.take("resolution")?,
            see_also: kw.take("see_also")?,
            severity: kw.take("severity")?,
            status: kw.take("status")?,
            summary: kw.take("summary")?,
            target: kw.take("target")?,
            url: kw.take("url")?,
            version: kw.take("version")?,
            whiteboard: kw.take("whiteboard")?,
            custom_fields: kw.into_string_map()?,
        })
    }
}

impl Merge<Params> for Parameters {
    fn merge(&mut self, other: Params) {
        let params = Self {
            alias: other.alias.map(|x| x.into_iter().collect()),
            assignee: other.assignee,
            blocks: other.blocks.map(|x| x.into_iter().collect()),
            cc: other.cc.map(|x| x.into_iter().collect()),
            component: other.component,
            depends: other.depends.map(|x| x.into_iter().collect()),
            description: other.description,
            groups: other.groups.map(|x| x.into_iter().collect()),
            keywords: other.keywords.map(|x| x.into_iter().collect()),
            os: other.os,
            platform: other.platform,
            priority: other.priority,
            product: other.product,
            qa: other.qa,
            resolution: other.resolution,
            see_also: other.see_also.map(|x| x.into_iter().collect()),
            severity: other.severity,
            status: other.status,
            summary: other.summary,
            target: other.target,
            url: other.url,
            version: other.version,
            whiteboard: other.whiteboard,
            custom_fields: other.custom_fields,
            ..Default::default()
        };

        self.merge(params)
    }
}

pub(crate) fn send(
    service: &bugzilla::Bugzilla,
    kwargs: Option<&Bound<'_, PyDict>>,
) -> PyResult<impl std::future::Future<Output = PyResult<u64>> + Send + use<>> {
    let mut kwargs = Kwargs::try_from(kwargs)?;
    let template: Option<StrOrList> = kwargs.take("template")?;
    let params = Params::try_from(kwargs)?;

    let mut request = service.create();

    // merge attributes from templates
    if let Some(values) = template {
        for value in values {
            request.load_template(&value)?;
        }
    }

    // function parameters override template
    request.params.merge(params);

    Ok(async move {
        let id = request.send().await?;
        Ok(id)
    })
}
