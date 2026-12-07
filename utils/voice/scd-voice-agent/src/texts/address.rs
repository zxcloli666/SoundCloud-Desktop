use crate::types::{VoiceAddress, VoiceListenerConfig, VoiceRelationConfig, VoiceRelationRole};

pub fn role_address(role: Option<VoiceRelationRole>) -> Option<VoiceAddress> {
    match role? {
        VoiceRelationRole::Friend | VoiceRelationRole::Mentor => Some(VoiceAddress::Informal),
        VoiceRelationRole::Assistant | VoiceRelationRole::Butler => Some(VoiceAddress::Formal),
        VoiceRelationRole::Own => None,
    }
}

pub fn address_of(
    listener: &VoiceListenerConfig,
    relation: &VoiceRelationConfig,
) -> Option<VoiceAddress> {
    listener.address.or_else(|| role_address(relation.role))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listener(address: Option<VoiceAddress>) -> VoiceListenerConfig {
        VoiceListenerConfig {
            gender: None,
            name: String::new(),
            address,
        }
    }

    fn relation(role: Option<VoiceRelationRole>) -> VoiceRelationConfig {
        VoiceRelationConfig {
            role,
            own: String::new(),
        }
    }

    #[test]
    fn the_roles_have_their_usual_address() {
        let usual = |role| address_of(&listener(None), &relation(Some(role)));
        assert_eq!(
            usual(VoiceRelationRole::Friend),
            Some(VoiceAddress::Informal)
        );
        assert_eq!(
            usual(VoiceRelationRole::Mentor),
            Some(VoiceAddress::Informal)
        );
        assert_eq!(
            usual(VoiceRelationRole::Assistant),
            Some(VoiceAddress::Formal)
        );
        assert_eq!(usual(VoiceRelationRole::Butler), Some(VoiceAddress::Formal));
        assert_eq!(usual(VoiceRelationRole::Own), None);
        assert_eq!(address_of(&listener(None), &relation(None)), None);
    }

    #[test]
    fn the_listener_choice_beats_the_role() {
        let said = address_of(
            &listener(Some(VoiceAddress::Formal)),
            &relation(Some(VoiceRelationRole::Friend)),
        );
        assert_eq!(said, Some(VoiceAddress::Formal));
    }
}
